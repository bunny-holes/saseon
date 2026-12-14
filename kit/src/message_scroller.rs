// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/message_scroller.rs.
// Changed by saseon: kept the bookkeeping of `MessageScrollerState`, as `MessageScrollerList`, without its entity:
// saseon's `message_scroller::MessageScrollerState` is the entity and holds it. So a method says what it did instead of
// notifying (`splice`, `remeasure_items`, `scroll_to_item` and `scroll_to_offset` return whether they changed the list,
// as Kit's do; the rest always change it), the scroll handler calls the function it is given after the scroll, and
// `notify_if_scrolled_changed` became `scrolled_changed`, which says whether to notify. `is_scrolled_up` takes the view
// as at the end when no row stands at its top and the list cannot tell its end by height, where Kit's took it as above
// the end: a long list aligned to the bottom, scrolled back to its end by the wheel, was scrolled up until the next
// layout followed its tail again, and its observers were not told it came back. The list's alignment and
// margin are given to `new`, where Kit's are `ListAlignment::Top`, 400px and `with_alignment`. Removed the uniform row
// height (`with_uniform_item_height`, `hint_for_rows_added_out_of_view`, `apply_pending_uniform_item_height`) and
// `remeasure`, which no saseon list uses, and the element, `MessageScroller`, whose look is Kit's design: saseon's
// draws its own. Added `list_state`, which saseon's element and its page keys read. Wrote the docs again.

//! The bookkeeping of GPUI Kit's `MessageScrollerState`: a GPUI list that follows its tail, keeps the rows in view in
//! place when rows come before them, and measures again the rows a change reaches.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use gpui::{App, FollowMode, ListAlignment, ListOffset, ListState, Pixels, px};

/// What a scroll can change of what the list reports: whether it is scrolled up, and whether it follows its tail.
#[derive(Clone, Copy, PartialEq, Eq)]
struct ScrolledState {
    scrolled_up: bool,
    following_tail: bool,
}

/// A GPUI list kept as GPUI Kit's `MessageScrollerState` keeps it: it follows new rows at its end until the reader
/// scrolls away and again once they come back, keeps the rows in view where they are when rows come before them, and
/// measures again the rows whose room a change alters. The message data stays with the caller, who reads it as the
/// list's rows are made.
pub struct MessageScrollerList {
    list_state: ListState,
    /// What a scroll last reported, see [`Self::scrolled_changed`].
    reported: Cell<Option<ScrolledState>>,
}

impl MessageScrollerList {
    /// A list of `item_count` rows that follows its tail, aligned by `alignment`, which measures `overdraw` around the
    /// rows in view. After each scroll, once GPUI has let go of the list, it calls `on_scroll`, which may read the list
    /// and ask [`Self::scrolled_changed`].
    pub fn new(
        item_count: usize,
        alignment: ListAlignment,
        overdraw: Pixels,
        on_scroll: impl Fn(&mut App) + 'static,
    ) -> Self {
        let list_state = ListState::new(item_count, alignment, overdraw);
        list_state.set_follow_mode(FollowMode::Tail);
        let on_scroll: Rc<dyn Fn(&mut App)> = Rc::new(on_scroll);
        list_state.set_scroll_handler(move |_, _, cx| {
            let on_scroll = Rc::clone(&on_scroll);
            cx.defer(move |cx| on_scroll(cx));
        });
        Self {
            list_state,
            reported: Cell::new(None),
        }
    }

    /// The GPUI list, for the element that draws it and its scrollbar.
    pub fn list_state(&self) -> &ListState {
        &self.list_state
    }

    /// Whether the last scroll changed whether the list is scrolled up or follows its tail, since the last time this
    /// was asked. An observer is notified only then: the list already draws the view that holds it again on every
    /// scroll, and a notification on every scroll would make that view count as changed, so a cached view would make
    /// all its rows again each frame. An observer that needs the exact place reads [`Self::logical_scroll_top`].
    pub fn scrolled_changed(&self) -> bool {
        let now = ScrolledState {
            scrolled_up: self.is_scrolled_up(),
            following_tail: self.is_following_tail(),
        };
        self.reported.replace(Some(now)) != Some(now)
    }

    /// How many rows the list holds.
    pub fn item_count(&self) -> usize {
        self.list_state.item_count()
    }

    /// Whether the reader has scrolled away from the newest rows. A list too short to scroll is never scrolled up.
    ///
    /// While the list has rows it has not measured, it cannot tell its end by height, and takes the view as there when
    /// no row stands at its top ([`Self::logical_scroll_top`] at [`Self::item_count`]): a list aligned to the bottom
    /// that shows its end, or any list right after [`Self::scroll_to_end`].
    pub fn is_scrolled_up(&self) -> bool {
        self.list_state.max_offset_for_scrollbar().y > px(0.)
            && !self.list_state.is_following_tail()
            && !self
                .list_state
                .is_scrolled_to_end()
                .unwrap_or_else(|| self.logical_scroll_top().item_ix >= self.item_count())
    }

    /// Whether the list follows its tail: it goes to its end on each layout.
    pub fn is_following_tail(&self) -> bool {
        self.list_state.is_following_tail()
    }

    /// The row at the top of the view and how far into it the list is scrolled.
    ///
    /// The wheel, the scrollbar, [`Self::scroll_to_item`] and [`Self::scroll_to_offset`] change it at once.
    /// [`Self::scroll_to_end`] and following the tail settle it when the list next lays out: until then `item_ix` is
    /// [`Self::item_count`]. A list aligned to the bottom keeps that `item_ix` for as long as it shows its end.
    pub fn logical_scroll_top(&self) -> ListOffset {
        self.list_state.logical_scroll_top()
    }

    /// Puts `item_count` rows in place of every row, and follows the tail again.
    pub fn reset(&self, item_count: usize) {
        self.list_state.reset(item_count);
        self.list_state.set_follow_mode(FollowMode::Tail);
    }

    /// Puts `count` new rows in place of the rows in `old_range`, unless the range is outside the list: then it changes
    /// nothing and returns `false`.
    ///
    /// The element pads the last row and the first, and a splice can change which rows those are, so the new last row,
    /// the row before the splice and, at the start, the new first row and the old one are measured again.
    pub fn splice(&self, old_range: Range<usize>, count: usize) -> bool {
        if !self.valid_range(&old_range) {
            return false;
        }

        let neighbor = old_range.start.checked_sub(1);
        let touches_start = old_range.start == 0;
        self.list_state.splice(old_range, count);

        if let Some(last) = self.list_state.item_count().checked_sub(1) {
            self.list_state.remeasure_items(last..last + 1);
            if let Some(neighbor) = neighbor.filter(|neighbor| *neighbor != last) {
                self.list_state.remeasure_items(neighbor..neighbor + 1);
            }
        }

        if touches_start {
            for index in [0, count] {
                if index < self.list_state.item_count() {
                    self.list_state.remeasure_items(index..index + 1);
                }
            }
        }

        true
    }

    /// Puts `count` rows after the last one.
    pub fn append(&self, count: usize) -> bool {
        let item_count = self.list_state.item_count();
        self.splice(item_count..item_count, count)
    }

    /// Puts `count` rows before the first one; the rows in view stay where they are.
    pub fn prepend(&self, count: usize) -> bool {
        self.splice(0..0, count)
    }

    /// Measures the rows in `range` again, keeping the view in place by the row at its top, unless the range is outside
    /// the list: then it returns `false`.
    pub fn remeasure_items(&self, range: Range<usize>) -> bool {
        if !self.valid_range(&range) {
            return false;
        }

        self.list_state.remeasure_items(range);
        true
    }

    /// Puts the top of the row at `index` at the top of the view, if the list holds it.
    pub fn scroll_to_item(&self, index: usize) -> bool {
        self.scroll_to_offset(ListOffset {
            item_ix: index,
            offset_in_item: px(0.),
        })
    }

    /// Goes to a place [`Self::logical_scroll_top`] gave, if the list holds its row: a saved place comes back to the
    /// pixel, where [`Self::scroll_to_item`] puts the top of the row at the top of the view.
    pub fn scroll_to_offset(&self, offset: ListOffset) -> bool {
        if offset.item_ix >= self.list_state.item_count() {
            return false;
        }

        self.list_state.scroll_to(offset);
        true
    }

    /// Goes to the newest row and follows the tail again.
    pub fn scroll_to_end(&self) {
        self.list_state.set_follow_mode(FollowMode::Tail);
        self.list_state.scroll_to_end();
    }

    fn valid_range(&self, range: &Range<usize>) -> bool {
        range.start <= range.end && range.end <= self.list_state.item_count()
    }
}
