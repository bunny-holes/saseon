//! A long list that starts at the bottom, as a conversation does: GPUI Kit's `MessageScroller`, in saseon's design. It
//! draws only the rows in view and measures a margin above and below them, however many rows it has, follows new rows
//! only while it is at the bottom, and tells the app which rows are in view.
//!
//! The app makes a [`MessageScrollerState`] entity for each list, keeps it, and tells it each change with GPUI Kit's
//! methods ([`MessageScrollerState::append`], [`MessageScrollerState::prepend`], [`MessageScrollerState::splice`],
//! [`MessageScrollerState::remeasure_items`], [`MessageScrollerState::reset`]); the list never rebuilds its rows. How the
//! state keeps GPUI's `list`, following its tail and holding the rows in view in place when rows come before them, is
//! Kit's own, from `saseon-kit`. The list is aligned to the bottom. Where the view is, at the top, between or at the
//! bottom, and which rows it shows, are read from the list after each frame's layout, so the wheel, the scrollbar, the
//! keys and the state's own moves reach the ends the same way. Each row goes by a key the app gives it, so what the row
//! keeps (focus, its place for assistive technology) stays with it when rows come before it or go.
//!
//! Where it is not Kit's: the row renderer gives a [`MessageRow`], the row's key with what it shows, where Kit's gives
//! the element alone, which GPUI's list keeps under its place; the key to the bottom comes when rows came unseen or the
//! app holds newer ones ([`MessageScroller::newer`]), not whenever the list is scrolled up, and its words are made from
//! the number of rows that came ([`MessageScroller::with_jump_button_label`]); the list is a `List` to assistive
//! technology, not a `Log`; it tells the rows in view ([`MessageScroller::on_visible_range_change`]); pages and the ends
//! are keys away ([`MessageScrollerState::scroll_page_up`], [`MessageScrollerState::scroll_to_start`]), and a head can
//! stand before the rows ([`MessageScroller::head`]). It has none of Kit's rows of one height, bounce at the ends, fade
//! at the bottom or moving key, which are Kit's design.

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
    ListAlignment, ListOffset, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, list, point,
    prelude::FluentBuilder as _, px,
};
use gpui_base::Scrollbar;
use saseon_kit::live_region::LiveRegion;
use saseon_kit::message_scroller::MessageScrollerList;

use crate::Sizable as _;
use crate::button::Button;
use crate::theme::{ActiveTheme as _, Tone};

/// How far above and below the view rows are measured, so a scroll does not show them coming in. A row in the margin is
/// made and laid out, not painted. Its size is kept, so a later frame lays out only the rows in view and the margin's
/// rows it has not measured, until the list's width changes: GPUI then drops every size it kept, and the frame lays out
/// the whole margin again. So each frame of a window resize, or of a sidebar opening, measures the margin anew: in a
/// 400px view of a long list of rows 40px tall it makes 60 rows at the bottom and 110 in the middle, where a 1,000px
/// margin made 35 and 60, and a frame with no change makes 10. Shorter rows make more.
///
/// A page is no longer than the margin (`turn_page`), so a view up to 2,222px tall turns 0.9 of itself, and a taller
/// one 2,000px. Until the list's next layout, a page goes no farther than what the pages and the wheel turned since
/// left of the margin on its side, and the wheel turned past the margin stops at its edge (`hold_to_margin`): GPUI's
/// list counts the rows beyond it, which it has not measured, as nothing, and would land far along the list.
const OVERDRAW: f32 = 2_000.;
/// How much of the view a page turn moves: the rest stays in sight, so the reader sees where they were.
const PAGE: f32 = 0.9;
/// How far the key to the newest rows stands above the bottom of the list.
const JUMP_INSET: f32 = 12.;
/// How many rows from the first one the top of the view counts as at the top, so older rows are asked for a little
/// before the reader runs out of them.
const NEAR_FIRST: usize = 5;
/// What the key to the newest rows says, and what is announced when rows come unseen, until the app gives its own words
/// ([`MessageScroller::with_jump_button_label`]): GPUI Kit's.
const JUMP_LABEL: &str = "Jump to latest";

type Hook = Rc<dyn Fn(&mut Window, &mut App)>;
type RangeHook = Rc<dyn Fn(&Range<usize>, &mut Window, &mut App)>;

/// What a frame's layout found of the ends ([`MessageScrollerState::reached`]).
struct Reached {
    /// Whether the view has just come to the first row.
    first: bool,
    /// Whether it has just come back to the bottom.
    last: bool,
    /// Whether pages turned after a jump turned now, so the view needs another frame.
    again: bool,
}

/// What a [`MessageScroller`] keeps between frames: its rows' sizes, where it is scrolled to, how many rows came at the
/// end while it was scrolled away, and which rows were last in view. The app makes one per list with
/// `cx.new(|cx| MessageScrollerState::new(count, cx))`, keeps it, and tells it every change.
///
/// Each change and each move notifies the state, as GPUI Kit's does, so a view that drew the list draws again. A scroll
/// by the wheel, the scrollbar or a row asking to be shown notifies it only when it changes whether the list is
/// scrolled up or follows its tail ([`Self::is_scrolled_up`], [`Self::is_following_tail`]): the wheel's at once, the
/// others' after the list's next layout. The list draws its view again on every scroll itself. The state keeps none of
/// the list's hooks, so a hook may hold the view that holds the state.
pub struct MessageScrollerState {
    list: MessageScrollerList,
    /// Rows that came at the end while the view was away from it.
    unseen: Cell<usize>,
    /// Whether the last frame found the view at the top: within a few rows of the first, or all rows in view.
    at_first: Cell<bool>,
    /// Whether the last frame found the view at the bottom.
    at_last: Cell<bool>,
    /// Whether the list's first item is the head rather than a row.
    head: Cell<bool>,
    /// How far from the top of the rows the last layout put the top of the view, which it measured the margin around.
    laid: Cell<Pixels>,
    /// Whether the view has jumped since the last layout ([`Self::scroll_to_end`], [`Self::scroll_to_start`],
    /// [`Self::scroll_to_item`], [`Self::reset`]): to where that layout measured no margin.
    jumped: Cell<bool>,
    /// The pages turned while the view had jumped, down positive, which the next layout turns.
    queued: Cell<i32>,
    /// The rows the last frame showed and told; none before the first frame, and from a change that reaches them until
    /// the next frame tells them again.
    visible: RefCell<Option<Range<usize>>>,
    /// The item, counted as the list counts them (the head first), that carries the room above the rows
    /// ([`MessageScroller::inset`]): the first, but after a change at the front the one that carried it before, or none
    /// if the change took that away, until the next layout has measured the rows around the view
    /// ([`Self::settle_top`]).
    top_item: Cell<Option<usize>>,
    /// How much more room the first item carries above it than the others, as the last frame drew the list.
    top_room: Cell<Pixels>,
}

impl MessageScrollerState {
    /// A list of `item_count` rows, in view from the bottom, following new rows there.
    pub fn new(item_count: usize, cx: &mut Context<Self>) -> Self {
        let entity = cx.weak_entity();
        let on_scroll = move |cx: &mut App| {
            let Some(state) = entity.upgrade() else {
                return;
            };
            let changed = {
                let state = state.read(cx);
                state.hold_to_margin();
                state.list.scrolled_changed()
            };
            if changed {
                state.update(cx, |_, cx| cx.notify());
            }
        };
        let list =
            MessageScrollerList::new(item_count, ListAlignment::Bottom, px(OVERDRAW), on_scroll);
        // What it starts as is not a change.
        list.scrolled_changed();
        Self {
            list,
            unseen: Cell::new(0),
            at_first: Cell::new(false),
            at_last: Cell::new(true),
            head: Cell::new(false),
            laid: Cell::new(px(0.)),
            jumped: Cell::new(false),
            queued: Cell::new(0),
            visible: RefCell::new(None),
            top_item: Cell::new(Some(0)),
            top_room: Cell::new(px(0.)),
        }
    }

    /// How many rows the list holds, not counting its head.
    pub fn item_count(&self) -> usize {
        self.list.item_count() - self.head()
    }

    /// Whether the reader has scrolled away from the newest rows, where the list follows new rows. A list too short to
    /// scroll is never scrolled up.
    pub fn is_scrolled_up(&self) -> bool {
        self.list.is_scrolled_up()
    }

    /// Whether the list follows its tail: at the bottom, it goes on to each new row.
    pub fn is_following_tail(&self) -> bool {
        self.list.is_following_tail()
    }

    /// How many rows came after the last one ([`Self::append`], or a [`Self::splice`] at the end) while the reader was
    /// scrolled up, and are still there: a change that takes some of them away counts them no more. Rows put in
    /// between, before the ones that came, or changed are not counted. Back at the bottom, none.
    pub fn unseen(&self) -> usize {
        if self.is_scrolled_up() {
            self.unseen.get()
        } else {
            0
        }
    }

    /// The rows the last frame showed, any part of them: the first and, past it, the last, counted as the state counts
    /// them, the head not among them; empty while there are no rows. A row the list keeps drawn out of view because it
    /// holds the focus is not among them. `None` before the first frame, and after a change that reaches them
    /// ([`Self::reset`], [`Self::splice`]) until the next frame: their places are not known until it lays them out.
    pub fn visible_range(&self) -> Option<Range<usize>> {
        self.visible.borrow().clone()
    }

    /// Puts `item_count` rows in place of every row, and takes the view to the bottom, where it follows new rows. The
    /// rows that came unseen are forgotten, and so are the rows in view: they are other rows now, so the next frame
    /// tells them ([`MessageScroller::on_visible_range_change`]) even at the same places, or that none show. It counts
    /// as a jump ([`Self::scroll_page_up`]).
    pub fn reset(&mut self, item_count: usize, cx: &mut Context<Self>) {
        self.list.reset(item_count + self.head());
        self.top_item.set(Some(0));
        self.jumped.set(true);
        self.visible.replace(None);
        self.unseen.set(0);
        self.at_first.set(false);
        self.at_last.set(true);
        self.notify(cx);
    }

    /// Puts `count` rows in place of the rows in `old_range`, counted from the first row, and returns `true`; unless the
    /// range is outside the list: then it changes nothing and returns `false`. Only the rows it names, and the rows next
    /// to them whose room changes, are measured again. The rows in view stay where they are.
    ///
    /// Rows that come after the last one while the reader is scrolled up are counted as [`Self::unseen`], and rows taken
    /// from those are counted no more. Rows that come before the first one let [`MessageScroller::on_reach_first`] run
    /// again if the view is still near the top, so a short page of older rows asks for the next, and an empty one does
    /// not. A change among the rows in view or before them moves them or puts others in their places, so the next frame
    /// tells the rows in view ([`MessageScroller::on_visible_range_change`]) even at the same places.
    pub fn splice(
        &mut self,
        old_range: Range<usize>,
        count: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        let rows = self.item_count();
        let before_first = old_range.start == 0 && count > old_range.len();
        let scrolled_up = self.is_scrolled_up();
        let head = self.head();
        let items = old_range.start + head..old_range.end + head;
        let had = self.list.item_count();
        if !self.list.splice(items.clone(), count) {
            return false;
        }
        self.move_top(items, count, had);
        // The rows that came unseen are the last ones. Those the change takes away go from the count, and the rows it
        // puts among them or after them, while the reader is above, join it.
        let unseen = if scrolled_up {
            let came = self.unseen.get().min(rows);
            let first_unseen = rows - came;
            let taken = old_range
                .end
                .saturating_sub(old_range.start.max(first_unseen));
            let added = if old_range.start >= first_unseen {
                count
            } else {
                0
            };
            came - taken + added
        } else {
            0
        };
        self.unseen.set(unseen);
        if before_first {
            self.at_first.set(false);
        }
        let reaches_view = self
            .visible
            .borrow()
            .as_ref()
            .is_some_and(|seen| old_range.start < seen.end);
        if reaches_view {
            self.visible.replace(None);
        }
        self.notify(cx);
        true
    }

    /// Puts `count` rows after the last one. At the bottom the view follows them; above it they are counted as
    /// [`Self::unseen`].
    pub fn append(&mut self, count: usize, cx: &mut Context<Self>) -> bool {
        let rows = self.item_count();
        self.splice(rows..rows, count, cx)
    }

    /// Puts `count` rows before the first one, such as older rows read on demand. The rows in view stay where they are.
    pub fn prepend(&mut self, count: usize, cx: &mut Context<Self>) -> bool {
        self.splice(0..0, count, cx)
    }

    /// Measures the rows in `range` again, such as a message whose text changed, and returns `true`; unless the range is
    /// outside the list: then it returns `false`. The row at the top of the view stays where it is.
    pub fn remeasure_items(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> bool {
        let head = self.head();
        if !self
            .list
            .remeasure_items(range.start + head..range.end + head)
        {
            return false;
        }
        self.notify(cx);
        true
    }

    /// Puts the top of the row at `index` at the top of the view and returns `true`, if the list holds it; otherwise
    /// `false`. It counts as a jump ([`Self::scroll_page_up`]).
    pub fn scroll_to_item(&mut self, index: usize, cx: &mut Context<Self>) -> bool {
        if !self.list.scroll_to_item(index + self.head()) {
            return false;
        }
        self.top_to_first();
        self.jumped.set(true);
        self.notify(cx);
        true
    }

    /// Takes the view to the bottom, where it follows new rows again, and forgets the rows that came unseen. It counts as
    /// coming back to the bottom, so [`MessageScroller::on_reach_last`] runs after the next frame, and as a jump
    /// ([`Self::scroll_page_up`]).
    pub fn scroll_to_end(&mut self, cx: &mut Context<Self>) {
        self.go_to_end();
        self.top_to_first();
        self.jumped.set(true);
        self.notify(cx);
    }

    /// Takes the view to the very top, the head if there is one. It counts as reaching the first row, so
    /// [`MessageScroller::on_reach_first`] runs after the next frame, and as a jump ([`Self::scroll_page_up`]).
    pub fn scroll_to_start(&mut self, cx: &mut Context<Self>) {
        self.list.list_state().scroll_to(ListOffset::default());
        self.top_to_first();
        self.jumped.set(true);
        self.notify(cx);
    }

    /// Turns a page up: the view moves up 0.9 of its height, and the rows at its top go to its bottom. A page is at most
    /// 2,000px, the margin the list measures above the view, so a view taller than 2,222px moves 2,000px. Until the
    /// list's next layout a page goes no farther than what the pages and the wheel turned since left of that margin, and
    /// the wheel stops at its edge. Near the top it stops there.
    ///
    /// After a jump ([`Self::scroll_to_end`], [`Self::scroll_to_start`], [`Self::scroll_to_item`], [`Self::reset`]) the
    /// page waits for the list's next layout, which measures the margin where the view jumped to, and turns from there;
    /// the list then asks for one more frame. While the list is not laid out, as when it is hidden or its view's last
    /// frame is used again, the page waits with it.
    pub fn scroll_page_up(&mut self, cx: &mut Context<Self>) {
        self.turn_page(-1);
        self.notify(cx);
    }

    /// Turns a page down: the view moves down as far as a page up moves it up, so away from the top one up and one down
    /// come back. At the bottom it follows new rows again.
    pub fn scroll_page_down(&mut self, cx: &mut Context<Self>) {
        self.turn_page(1);
        self.notify(cx);
    }

    /// Moves the view by a page in `direction` (-1 up, 1 down) from where it is.
    ///
    /// GPUI counts a row it has not measured as 0px, so a goal above the rows measured around the view would land among
    /// rows measured earlier, far up the list: after the top and then the bottom were in view, the rows between count as
    /// nothing. Each layout measures the margin above and below the view where it lays it out, so until the next one a
    /// page goes no farther than what is left of that margin on its side, after the pages and the wheel turned since.
    /// A jump leaves the margin behind, so after one the page waits for the next layout ([`Self::reached`]).
    fn turn_page(&self, direction: i8) {
        if self.jumped.get() {
            self.queued.set(self.queued.get() + i32::from(direction));
            return;
        }
        let height = self.list.list_state().viewport_bounds().size.height;
        if height <= px(0.) {
            return;
        }
        let direction = f32::from(direction);
        let bottom = self.bottom();
        let top = self.top();
        let moved = (top - self.laid.get()) * direction;
        let step = (height * PAGE).min(px(OVERDRAW) - moved).max(px(0.));
        let goal = (top + step * direction).max(px(0.));
        // A goal less than a pixel short of the bottom is the bottom, as GPUI's own checks for the end take it: a
        // trackpad leaves the view at any fraction of a pixel, and GPUI would hold it there, above the bottom, and not
        // follow new rows.
        if direction > 0. && goal >= bottom - px(1.) {
            self.go_to_end();
        } else {
            self.list
                .list_state()
                .set_offset_from_scrollbar(point(px(0.), -goal));
        }
    }

    /// Brings the view back to the edge of the margin the last layout measured, after the wheel took it past.
    ///
    /// GPUI's list turns the wheel from where its last frame drew the view, by all the wheel turned since, over rows it
    /// counts by the sizes it knows: past the margin, rows it has not measured count as nothing, so two turns of 1,500px
    /// in a frame would take the view thousands of rows on. The wheel's move until the next layout stays within the
    /// margin, as the pages do ([`Self::turn_page`]), and the next layout measures the margin anew where it stopped.
    fn hold_to_margin(&self) {
        let laid = self.laid.get();
        let top = self.top();
        let goal = top
            .max(laid - px(OVERDRAW))
            .min(laid + px(OVERDRAW))
            .max(px(0.));
        if goal == top {
            return;
        }
        if goal >= self.bottom() - px(1.) {
            self.go_to_end();
        } else {
            self.list
                .list_state()
                .set_offset_from_scrollbar(point(px(0.), -goal));
        }
    }

    /// Notifies the state, and notes whether the list is scrolled up and follows its tail as they are now, so a frame
    /// after it notifies again only if its layout finds them changed (`MessageScroller`'s `ends`).
    fn notify(&self, cx: &mut Context<Self>) {
        self.list.scrolled_changed();
        cx.notify();
    }

    /// Takes the view to the bottom, where it follows new rows, and forgets the rows that came unseen.
    fn go_to_end(&self) {
        self.list.scroll_to_end();
        self.unseen.set(0);
    }

    /// How far the top of the view is from the top of the rows when it is at the bottom.
    fn bottom(&self) -> Pixels {
        self.list.list_state().max_offset_for_scrollbar().y
    }

    /// How far the top of the view is from the top of the rows.
    fn top(&self) -> Pixels {
        if self.at_bottom() {
            self.bottom()
        } else {
            -self.list.list_state().scroll_px_offset_for_scrollbar().y
        }
    }

    /// Whether the view is at the bottom, where the list follows new rows.
    fn at_bottom(&self) -> bool {
        self.list.logical_scroll_top().item_ix >= self.list.item_count()
    }

    /// Whether the list's first item is the head: 1 if it is, 0 if not.
    fn head(&self) -> usize {
        usize::from(self.head.get())
    }

    /// Puts the head before the first row or takes it away. A head that comes while the view is at the very top shows.
    fn show_head(&self, shown: bool) {
        if self.head.replace(shown) == shown {
            return;
        }
        let list = self.list.list_state();
        let had = self.list.item_count();
        if shown {
            let at_top = list.logical_scroll_top() == ListOffset::default();
            self.list.splice(0..0, 1);
            self.move_top(0..0, 1, had);
            if at_top {
                list.scroll_to(ListOffset::default());
                self.top_to_first();
            }
        } else {
            self.list.splice(0..1, 0);
            self.move_top(0..1, 0, had);
        }
    }

    /// Follows the item that carries the room above the rows through a change of the list's items in `items` to `count`
    /// new ones, the list having held `had` items. A change after it moves it, and a change of it takes it away; a list
    /// that held none gives the room to its first new item at once, as no rows were in view.
    fn move_top(&self, items: Range<usize>, count: usize, had: usize) {
        let top = match self.top_item.get() {
            _ if had == 0 => Some(0),
            Some(item) if item >= items.end => Some(item - items.len() + count),
            Some(item) if item >= items.start => None,
            top => top,
        };
        self.top_item.set(top);
    }

    /// Gives the room above the rows to the first item now, where a change at the front left it elsewhere, as a jump
    /// keeps no rows in view to hold still.
    fn top_to_first(&self) {
        let top = self.top_item.replace(Some(0));
        if top != Some(0) {
            self.remeasure_top(top);
        }
    }

    /// Measures again the first item and `top`, the one that carried the room above the rows.
    fn remeasure_top(&self, top: Option<usize>) {
        let count = self.list.item_count();
        for item in [Some(0), top].into_iter().flatten() {
            if item < count {
                self.list.remeasure_items(item..item + 1);
            }
        }
    }

    /// Gives the room above the rows to the first item, where a change at the front left it on another item or took it
    /// away, and keeps the rows in view where they are; says whether it did, as the next frame draws it.
    ///
    /// The change could not do it itself: the item the view's top is in may be the one that gains or loses the room,
    /// and the view would have to move onto rows the change brought, which no layout has measured. So the item that
    /// carried the room keeps it until the next layout, which measures the rows around the view, and this runs after it.
    /// The view then moves as far as the room moved under its top: down with the first item when it is in that item
    /// (unless it is at the very top, where it stays), and up onto the rows before when it is in the item that lost the
    /// room. At the bottom, following new rows, the list keeps its end in view itself. Without room above the rows
    /// there is nothing to move.
    fn settle_top(&self) -> bool {
        let top = self.top_item.replace(Some(0));
        let room = self.top_room.get();
        if top == Some(0) || room <= px(0.) {
            return false;
        }
        let list = self.list.list_state();
        if !self.at_bottom() && !list.is_following_tail() {
            let ListOffset {
                item_ix,
                offset_in_item,
            } = list.logical_scroll_top();
            if item_ix == 0 {
                if offset_in_item > px(0.) {
                    list.scroll_to(ListOffset {
                        item_ix: 0,
                        offset_in_item: offset_in_item + room,
                    });
                }
            } else if top == Some(item_ix) {
                // Above the room the item lost, the rows before it, and the first of them gained that room.
                let y = self.top();
                if y < room {
                    list.scroll_to(ListOffset {
                        item_ix: 0,
                        offset_in_item: y,
                    });
                } else {
                    list.scroll_by(-room);
                    let moved = list.logical_scroll_top();
                    if moved.item_ix == 0 {
                        list.scroll_to(ListOffset {
                            item_ix: 0,
                            offset_in_item: moved.offset_in_item + room,
                        });
                    }
                }
            }
        }
        self.remeasure_top(top);
        true
    }

    /// Notes which ends the view is at, after a frame's layout, and says which of them, the first and the last, it has
    /// just reached. Rows that all fit in the view are at the top as well as at the bottom, so a short list asks for
    /// older rows too.
    ///
    /// The layout measured a margin around the view, where the pages turned until the next one may go. Pages turned
    /// after a jump waited for it, and turn now; it says whether they did, as the frame then drew the view where it
    /// jumped to, and the view needs another.
    fn reached(&self) -> Reached {
        self.laid.set(self.top());
        let list_state = self.list.list_state();
        let count = list_state.item_count();
        let top = list_state.logical_scroll_top().item_ix;
        let fits = count > 0
            && list_state.viewport_bounds().size.height > px(0.)
            && list_state.max_offset_for_scrollbar().y <= px(0.);
        let at_last = top >= count;
        let at_first = fits || !at_last && top < self.head() + NEAR_FIRST;
        if at_last {
            self.unseen.set(0);
        }
        let first = !self.at_first.replace(at_first) && at_first;
        let last = !self.at_last.replace(at_last) && at_last;
        let queued = if self.jumped.replace(false) {
            self.queued.replace(0)
        } else {
            0
        };
        let direction = if queued < 0 { -1 } else { 1 };
        for _ in 0..queued.unsigned_abs() {
            self.turn_page(direction);
        }
        Reached {
            first,
            last,
            again: queued != 0,
        }
    }

    /// Notes the rows a frame showed, the first and the last of them, and gives them if they are not the ones the last
    /// frame told, or if a change reached those since.
    fn see(&self, shown: Option<(usize, usize)>) -> Option<Range<usize>> {
        let seen = shown.map_or(0..0, |(first, last)| first..last + 1);
        if self.visible.borrow().as_ref() == Some(&seen) {
            return None;
        }
        self.visible.replace(Some(seen.clone()));
        Some(seen)
    }
}

/// One row of a [`MessageScroller`]: the key it goes by and what it shows. The key stays with the row however rows come
/// before it or go, such as the id of the message it shows; it is what the row's state, its focus and its place for
/// assistive technology are kept under. Keys differ from one another and from `"head"`.
pub struct MessageRow {
    key: ElementId,
    element: AnyElement,
}

impl MessageRow {
    /// A row that goes by `key` and shows `element`.
    pub fn new(key: impl Into<ElementId>, element: impl IntoElement) -> Self {
        Self {
            key: key.into(),
            element: element.into_any_element(),
        }
    }
}

type RenderRow = Box<dyn FnMut(usize, &mut Window, &mut App) -> MessageRow>;
type RenderHead = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type JumpLabel = Box<dyn Fn(usize) -> SharedString>;

/// The rows a frame showed so far, the first and the last.
type Shown = Rc<Cell<Option<(usize, usize)>>>;

/// A long list of rows that starts at the bottom: a conversation, a log. GPUI Kit's `MessageScroller`, in saseon's
/// design. Rows fewer than fill it sit at its bottom. Each frame makes, lays out and draws only the rows in view, and
/// lays out the rows of a margin around them it has not yet measured, so a frame costs the same for a hundred rows as
/// for a hundred thousand.
///
/// It follows new rows while it is at the bottom and stays put while the reader is above it; rows put before the first
/// one leave the rows in view where they were. Above the bottom, a key to it comes once rows have come at the end
/// unseen, or when the app says it holds newer rows than the list ([`Self::newer`]), and assistive technology is told
/// of the rows that came. A scrollbar at its right edge shows while the list scrolls, as GPUI Kit's does. After each
/// frame it tells the app which rows are in view when they change ([`Self::on_visible_range_change`]).
///
/// A head, if given, stands before the first row and scrolls with the rows, such as a mark that the conversation starts
/// there. Assistive technology reads the list with its name and each row as an item, "k of n": its place among the rows
/// the state holds, the head not counted. It is told only of the rows drawn, so the keys move the view for it: the app
/// binds them to [`MessageScrollerState::scroll_page_up`], [`MessageScrollerState::scroll_page_down`],
/// [`MessageScrollerState::scroll_to_start`] and [`MessageScrollerState::scroll_to_end`].
#[derive(IntoElement)]
pub struct MessageScroller {
    id: ElementId,
    state: Entity<MessageScrollerState>,
    render_row: RenderRow,
    accessibility_label: Option<SharedString>,
    gap: Pixels,
    inset: (Pixels, Pixels),
    newer: bool,
    head: Option<RenderHead>,
    scrollbar: bool,
    jump_button: bool,
    jump_button_label: Option<JumpLabel>,
    jump_to_latest: Option<Hook>,
    reach_first: Option<Hook>,
    reach_last: Option<Hook>,
    visible_range_change: Option<RangeHook>,
}

impl MessageScroller {
    /// A list of the rows `state` holds, each made by `render_row` from its place, the oldest first, with the key it goes
    /// by ([`MessageRow`]).
    pub fn new(
        id: impl Into<ElementId>,
        state: Entity<MessageScrollerState>,
        render_row: impl FnMut(usize, &mut Window, &mut App) -> MessageRow + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            state,
            render_row: Box::new(render_row),
            accessibility_label: None,
            gap: px(0.),
            inset: (px(0.), px(0.)),
            newer: false,
            head: None,
            scrollbar: true,
            jump_button: true,
            jump_button_label: None,
            jump_to_latest: None,
            reach_first: None,
            reach_last: None,
            visible_range_change: None,
        }
    }

    /// The name assistive technology reads for the list.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// The room between two rows.
    #[must_use]
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = gap;
        self
    }

    /// The room between the rows and the list's sides (`x`) and its top and bottom (`y`). The first row and the last
    /// carry it, as GPUI Kit's list padding rides on them, so it scrolls with the rows and counts in how far the list
    /// scrolls: the scrollbar reaches the last row, and the list finds its bottom. Rows that come before the first one,
    /// or a change of the first rows, leave the rows in view where they are all the same: the row that carried the
    /// room above keeps it until the list's next layout, and the room then goes to the first row as the view moves with
    /// it.
    #[must_use]
    pub fn inset(mut self, x: Pixels, y: Pixels) -> Self {
        self.inset = (x, y);
        self
    }

    /// Says that the app holds rows newer than the list's last one, so the key to the bottom shows there too.
    #[must_use]
    pub fn newer(mut self, newer: bool) -> Self {
        self.newer = newer;
        self
    }

    /// Puts `head` before the first row, or takes it away when `None`.
    #[must_use]
    pub fn head(
        mut self,
        head: Option<impl Fn(&mut Window, &mut App) -> AnyElement + 'static>,
    ) -> Self {
        self.head = head.map(|head| Box::new(head) as RenderHead);
        self
    }

    /// Whether a scrollbar stands at the list's right edge; it does unless told. It shows while the list scrolls and
    /// for two seconds after, as the behaviour layer's does, over the rows.
    #[must_use]
    pub fn scrollbar(mut self, scrollbar: bool) -> Self {
        self.scrollbar = scrollbar;
        self
    }

    /// Whether the key to the bottom comes above it, when rows came unseen or the app holds newer ones; it does unless
    /// told. Without it, assistive technology is still told of the rows that came.
    #[must_use]
    pub fn jump_button(mut self, jump_button: bool) -> Self {
        self.jump_button = jump_button;
        self
    }

    /// The words of the key to the bottom, which `label` makes from the number of rows that came unseen, and what
    /// assistive technology is told when they come. "Jump to latest", GPUI Kit's, until given.
    #[must_use]
    pub fn with_jump_button_label(
        mut self,
        label: impl Fn(usize) -> SharedString + 'static,
    ) -> Self {
        self.jump_button_label = Some(Box::new(label));
        self
    }

    /// Runs `hook` when the key to the bottom is pressed, after the view has gone there.
    #[must_use]
    pub fn on_jump_to_latest(mut self, hook: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.jump_to_latest = Some(Rc::new(hook));
        self
    }

    /// Runs `hook`, after the frame, when the view comes within a few rows of the first one, such as to read older rows.
    /// It runs again when rows have come before the first one and the view is still there. Rows that all fit in the view
    /// are at the top too. A list made without it in a later frame runs nothing.
    #[must_use]
    pub fn on_reach_first(mut self, hook: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.reach_first = Some(Rc::new(hook));
        self
    }

    /// Runs `hook`, after the frame, when the view comes back to the bottom, such as to read the newest rows again.
    /// A list made without it in a later frame runs nothing.
    #[must_use]
    pub fn on_reach_last(mut self, hook: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.reach_last = Some(Rc::new(hook));
        self
    }

    /// Runs `hook`, after the frame, with the rows in view ([`MessageScrollerState::visible_range`]) when they are not the
    /// rows the frame before showed: the first frame, a scroll, rows that came into view or went. A change among the
    /// rows in view or before them ([`MessageScrollerState::splice`], [`MessageScrollerState::reset`]) runs it after the
    /// next frame even when the places are the same, as other rows stand in them. A frame that shows the same rows runs
    /// nothing, and only the rows drawn are looked at, so it costs as much for a hundred thousand rows as for a hundred.
    /// A list made without it in a later frame runs nothing.
    #[must_use]
    pub fn on_visible_range_change(
        mut self,
        hook: impl Fn(&Range<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.visible_range_change = Some(Rc::new(hook));
        self
    }
}

/// A row's mark of being drawn in view: as the list paints the row, it notes the row among those `shown` if any of it is
/// inside what the list and what holds it let show. The list paints only the rows in view and a focused row out of it,
/// so a frame marks no more rows than it shows, and one more. It marks when painted, not when placed: a row that asks to
/// be scrolled into view makes the list place its rows again, and only the last placing is painted.
fn mark(row: usize, shown: Shown) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            #[cfg(test)]
            tests::MARKED.with(|marked| marked.set(marked.get() + 1));
            if bounds.intersects(&window.content_mask().bounds) {
                let (first, last) = shown
                    .get()
                    .map_or((row, row), |(first, last)| (first.min(row), last.max(row)));
                shown.set(Some((first, last)));
            }
        },
    )
    .absolute()
    .inset_0()
}

impl RenderOnce for MessageScroller {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            state,
            mut render_row,
            accessibility_label,
            gap,
            inset,
            newer,
            head,
            scrollbar,
            jump_button,
            jump_button_label,
            jump_to_latest,
            reach_first,
            reach_last,
            visible_range_change,
        } = self;
        let half = gap / 2.;
        let end = inset.1.max(half);
        let (list_state, count, unseen, scrolled_up, top_item) = {
            let state = state.read(cx);
            state.show_head(head.is_some());
            state.top_room.set(end - half);
            (
                state.list.list_state().clone(),
                state.item_count(),
                state.unseen(),
                state.is_scrolled_up(),
                state.top_item.get(),
            )
        };
        let items = list_state.item_count();
        let label = jump_button_label.unwrap_or_else(|| Box::new(|_| JUMP_LABEL.into()));
        let came = scrolled_up && unseen > 0;
        let announced = if came {
            label(unseen)
        } else {
            SharedString::default()
        };
        let theme = cx.theme();
        let (thumb, thumb_held) = (theme.tone(Tone::Muted), theme.tone(Tone::Ink));
        let has_head = head.is_some();
        let shown: Shown = Rc::new(Cell::new(None));
        let marks = Rc::clone(&shown);
        // The inset rides on the first item and the last, the gap on every one, so both scroll with the rows and count
        // in how far the list scrolls. Right after a change at the front the room above rides on the item that had it
        // ([`MessageScrollerState::settle_top`]).
        let rows = list(list_state.clone(), move |ix, window, cx| {
            let item = match &head {
                Some(head) if ix == 0 => div().id("head").child(head(window, cx)),
                _ => {
                    let row = ix - usize::from(has_head);
                    let MessageRow { key, element } = render_row(row, window, cx);
                    div()
                        .id(key)
                        .role(Role::ListItem)
                        .aria_position_in_set(row + 1)
                        .aria_size_of_set(count)
                        .relative()
                        .child(element)
                        .child(mark(row, Rc::clone(&marks)))
                }
            };
            item.px(inset.0)
                .pt(if Some(ix) == top_item { end } else { half })
                .pb(if ix + 1 == items { end } else { half })
                .into_any_element()
        })
        .size_full();
        // Where the view is and which rows it shows, read after the list has laid out and painted this frame's rows. The
        // room above the rows goes to the first item first, where a change at the front left it elsewhere. The hooks go
        // with this frame. A scroll that changed whether the list is scrolled up, and that no one told the state of, as
        // the scrollbar's or a row's asking to be shown, is told now.
        let watched = state.clone();
        let ends = canvas(
            |_, _, _| {},
            move |_, (), window, cx| {
                let (settled, reached, seen, scrolled) = {
                    let state = watched.read(cx);
                    let settled = state.settle_top();
                    let reached = state.reached();
                    (
                        settled,
                        reached,
                        state.see(shown.take()),
                        state.list.scrolled_changed(),
                    )
                };
                if settled || reached.again {
                    window.defer(cx, |window, _| window.refresh());
                }
                if scrolled {
                    window.defer(cx, move |_, cx| watched.update(cx, |_, cx| cx.notify()));
                }
                let hooks = [(reached.first, reach_first), (reached.last, reach_last)];
                for hook in hooks
                    .into_iter()
                    .filter_map(|(reached, hook)| hook.filter(|_| reached))
                {
                    window.defer(cx, move |window, cx| hook(window, cx));
                }
                if let (Some(seen), Some(hook)) = (seen, visible_range_change) {
                    window.defer(cx, move |window, cx| hook(&seen, window, cx));
                }
            },
        )
        .absolute()
        .size_0();
        let away = jump_button && (came || newer);
        let selector = id.clone();
        div()
            .id(id.clone())
            .debug_selector(move || selector.to_string())
            .role(Role::List)
            .when_some(
                accessibility_label,
                gpui::StatefulInteractiveElement::aria_label,
            )
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(rows)
            .child(ends)
            .when(scrollbar, |this| {
                this.child(
                    div().absolute().inset_0().child(
                        Scrollbar::vertical(&list_state)
                            .id((id.clone(), "scrollbar"))
                            .viewport_from_layout()
                            .styles(|styles| {
                                styles
                                    .thumb(|style| style.bg(thumb))
                                    .thumb_hover(|style| style.bg(thumb_held))
                                    .thumb_active(|style| style.bg(thumb_held))
                            }),
                    ),
                )
            })
            .child(
                LiveRegion::new((id.clone(), "came"), announced)
                    .absolute()
                    .size_0()
                    .overflow_hidden(),
            )
            .when(away, |this| {
                let to_bottom = state.clone();
                let key = SharedString::from(format!("{id}-jump"));
                let selector = key.clone();
                this.child(
                    div()
                        .debug_selector(move || selector.to_string())
                        .absolute()
                        .bottom(px(JUMP_INSET))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .child(Button::new(key, label(unseen)).small().on_click(
                            move |_, window, cx| {
                                to_bottom.update(cx, MessageScrollerState::scroll_to_end);
                                if let Some(pressed) = &jump_to_latest {
                                    pressed(window, cx);
                                }
                                window.refresh();
                            },
                        )),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{
        AppContext as _, Bounds, InputEvent as _, Modifiers, MouseButton, Render, ScrollDelta,
        ScrollEvent, TestAppContext, TouchPhase, VisualTestContext, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};

    const ROW: f32 = 40.;
    const WIDTH: f32 = 320.;
    const HEIGHT: f32 = 400.;

    thread_local! {
        /// How many rows [`mark`] has looked at for whether they show.
        pub(super) static MARKED: Cell<usize> = const { Cell::new(0) };
    }

    /// A list whose rows are named by a key that moves with them, so a test can find a row after rows came before it.
    struct Probe {
        state: Entity<MessageScrollerState>,
        keys: Rc<RefCell<Vec<u64>>>,
        made: Rc<Cell<usize>>,
        /// The rows whose kept state was made new, each time, by key.
        kept: Rc<RefCell<Vec<u64>>>,
        heard: Rc<RefCell<Vec<&'static str>>>,
        /// The rows in view, each time the list told them.
        seen: Rc<RefCell<Vec<Range<usize>>>>,
        /// How many times the key to the bottom was pressed.
        pressed: Rc<Cell<usize>>,
        head: bool,
        /// Whether the list is made with its hooks at the ends.
        listening: bool,
        /// The room above and below the rows.
        inset: Pixels,
        /// The row, by key, that asks in its next frame to be scrolled into view, as a text field does for its caret.
        shows_itself: Rc<Cell<Option<u64>>>,
        /// Where each frame painted the rows it drew, by key: the top of the row's line.
        painted: Rc<RefCell<Vec<(u64, Pixels)>>>,
        /// How tall a box that cuts the list off below is, the list keeping its own height.
        clip: Option<f32>,
    }

    /// What a row keeps between frames under its key, as focus or a text field's state is kept, and the row's key.
    #[derive(IntoElement)]
    struct Kept(Rc<RefCell<Vec<u64>>>, u64);

    impl RenderOnce for Kept {
        fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
            let Self(made, key) = self;
            window.use_keyed_state("kept", cx, move |_, _| made.borrow_mut().push(key));
            div()
        }
    }

    impl Probe {
        fn new(keys: impl IntoIterator<Item = u64>, cx: &mut App) -> Self {
            let keys: Vec<u64> = keys.into_iter().collect();
            let count = keys.len();
            Self {
                state: cx.new(|cx| MessageScrollerState::new(count, cx)),
                keys: Rc::new(RefCell::new(keys)),
                made: Rc::new(Cell::new(0)),
                kept: Rc::new(RefCell::new(Vec::new())),
                heard: Rc::new(RefCell::new(Vec::new())),
                seen: Rc::new(RefCell::new(Vec::new())),
                pressed: Rc::new(Cell::new(0)),
                head: false,
                listening: true,
                inset: px(0.),
                shows_itself: Rc::new(Cell::new(None)),
                painted: Rc::new(RefCell::new(Vec::new())),
                clip: None,
            }
        }

        fn clipped(mut self, height: f32) -> Self {
            self.clip = Some(height);
            self
        }

        /// Puts the rows of `keys` in place of the rows in `range`, as the app tells the state of a change.
        fn splice(
            &mut self,
            range: Range<usize>,
            keys: impl IntoIterator<Item = u64>,
            cx: &mut App,
        ) {
            let keys: Vec<u64> = keys.into_iter().collect();
            let count = keys.len();
            self.keys.borrow_mut().splice(range.clone(), keys);
            self.state
                .update(cx, |state, cx| state.splice(range, count, cx));
        }

        fn with_head(mut self) -> Self {
            self.head = true;
            self
        }

        fn with_inset(mut self, inset: f32) -> Self {
            self.inset = px(inset);
            self
        }

        fn prepend(&mut self, keys: impl IntoIterator<Item = u64>, cx: &mut App) {
            let keys: Vec<u64> = keys.into_iter().collect();
            let added = keys.len();
            self.keys.borrow_mut().splice(0..0, keys);
            self.state.update(cx, |state, cx| state.prepend(added, cx));
        }

        fn append(&mut self, keys: impl IntoIterator<Item = u64>, cx: &mut App) {
            let keys: Vec<u64> = keys.into_iter().collect();
            let added = keys.len();
            self.keys.borrow_mut().extend(keys);
            self.state.update(cx, |state, cx| state.append(added, cx));
        }

        fn drop_first(&mut self, count: usize, cx: &mut App) {
            self.keys.borrow_mut().drain(..count);
            self.state
                .update(cx, |state, cx| state.splice(0..count, 0, cx));
        }
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let hair = cx.theme().tone(Tone::Hair);
            let keys = Rc::clone(&self.keys);
            let made = Rc::clone(&self.made);
            let kept = Rc::clone(&self.kept);
            let (first, last) = (Rc::clone(&self.heard), Rc::clone(&self.heard));
            let seen = Rc::clone(&self.seen);
            let pressed = Rc::clone(&self.pressed);
            let shows_itself = Rc::clone(&self.shows_itself);
            let painted = Rc::clone(&self.painted);
            let listening = self.listening;
            let head = self.head.then_some(|_: &mut Window, _: &mut App| {
                div()
                    .id("start")
                    .debug_selector(|| "start".to_owned())
                    .role(Role::Label)
                    .aria_label("Start")
                    .h(px(ROW))
                    .into_any_element()
            });
            let scroller = MessageScroller::new("messages", self.state.clone(), move |ix, _, _| {
                made.set(made.get() + 1);
                let key = keys.borrow()[ix];
                let asks = Rc::clone(&shows_itself);
                let painted = Rc::clone(&painted);
                MessageRow::new(
                    ("row", key),
                    div()
                        .id(("line", key))
                        .debug_selector(move || format!("line-{key}"))
                        .role(Role::Label)
                        .aria_label(format!("Line {key}"))
                        .h(px(ROW))
                        .border_b_1()
                        .border_color(hair)
                        .child(Kept(Rc::clone(&kept), key))
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, (), _, _| {
                                    painted.borrow_mut().push((key, bounds.origin.y));
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                        .when(shows_itself.get() == Some(key), |row| {
                            row.child(
                                canvas(
                                    // The mark stands inside the row's border: the row is 40px from its top.
                                    move |bounds, window, _| {
                                        if asks.take().is_some() {
                                            window.request_autoscroll(Bounds::new(
                                                bounds.origin,
                                                size(bounds.size.width, px(ROW)),
                                            ));
                                        }
                                    },
                                    |_, (), _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            )
                        }),
                )
            })
            .accessibility_label("Lines")
            .inset(px(0.), self.inset)
            .head(head)
            .with_jump_button_label(|unseen| {
                if unseen == 0 {
                    "Newest".into()
                } else {
                    format!("{unseen} new").into()
                }
            })
            .on_visible_range_change(move |rows, _, _| seen.borrow_mut().push(rows.clone()))
            .on_jump_to_latest(move |_, _| pressed.set(pressed.get() + 1))
            .when(listening, |list| {
                list.on_reach_first(move |_, _| first.borrow_mut().push("first"))
                    .on_reach_last(move |_, _| last.borrow_mut().push("last"))
            });
            div().size_full().map(|this| match self.clip {
                Some(height) => this.child(
                    div().h(px(height)).overflow_hidden().child(
                        div()
                            .h(px(HEIGHT))
                            .w_full()
                            .flex_none()
                            .flex()
                            .flex_col()
                            .child(scroller),
                    ),
                ),
                None => this.child(scroller),
            })
        }
    }

    fn open(
        cx: &mut TestAppContext,
        probe: impl FnOnce(&mut App) -> Probe,
    ) -> (Entity<Probe>, VisualTestContext) {
        open_at(cx, HEIGHT, probe)
    }

    /// Opens the list in a view `height` tall.
    fn open_at(
        cx: &mut TestAppContext,
        height: f32,
        probe: impl FnOnce(&mut App) -> Probe,
    ) -> (Entity<Probe>, VisualTestContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, cx| probe(cx));
        let window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(WIDTH), px(height)));
        window.run_until_parked();
        (probe, window)
    }

    /// Runs `f` on the probe's state, as the app's keys and changes do.
    fn act<T>(
        probe: &Entity<Probe>,
        window: &mut VisualTestContext,
        f: impl FnOnce(&mut MessageScrollerState, &mut Context<MessageScrollerState>) -> T,
    ) -> T {
        window.update(|_, cx| {
            let state = probe.read(cx).state.clone();
            state.update(cx, f)
        })
    }

    /// Reads the probe's state.
    fn look<T>(
        probe: &Entity<Probe>,
        window: &mut VisualTestContext,
        f: impl FnOnce(&MessageScrollerState) -> T,
    ) -> T {
        window.update(|_, cx| {
            let state = probe.read(cx).state.clone();
            f(state.read(cx))
        })
    }

    fn page(probe: &Entity<Probe>, window: &mut VisualTestContext, up: bool) {
        act(probe, window, |state, cx| {
            if up {
                state.scroll_page_up(cx);
            } else {
                state.scroll_page_down(cx);
            }
        });
        draw(window);
    }

    /// Draws a frame. Marking the window for a frame is not enough: the frame comes with the next update.
    fn draw(window: &mut VisualTestContext) {
        window.refresh().expect("the test window is open");
        window.update(|_, _| {});
        window.run_until_parked();
    }

    fn wheel_event(dy: f32) -> ScrollEvent {
        ScrollEvent {
            position: point(px(WIDTH / 2.), px(HEIGHT / 2.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            ..ScrollEvent::default()
        }
    }

    /// Turns the wheel over the list by `dy` (up is positive, as the wheel gives it) and draws the frame after it.
    fn wheel(window: &mut VisualTestContext, dy: f32) {
        window.simulate_event(wheel_event(dy));
        draw(window);
    }

    /// Turns the wheel up until the top: each frame measures the rows a margin above the view, so a reader reaches
    /// rows not yet measured one turn after another.
    fn to_top(window: &mut VisualTestContext) {
        for _ in 0..10 {
            wheel(window, 10_000.);
        }
    }

    fn top_of(window: &mut VisualTestContext, selector: String) -> Option<Pixels> {
        let selector: &'static str = Box::leak(selector.into_boxed_str());
        window.debug_bounds(selector).map(|bounds| bounds.origin.y)
    }

    fn line(key: u64) -> String {
        format!("line-{key}")
    }

    fn read<T>(
        probe: &Entity<Probe>,
        window: &mut VisualTestContext,
        f: impl FnOnce(&Probe) -> T,
    ) -> T {
        window.update(|_, cx| f(probe.read(cx)))
    }

    /// Makes `change` and draws, and says where each frame from then on painted the row named `key`.
    fn painted_through(
        probe: &Entity<Probe>,
        window: &mut VisualTestContext,
        key: u64,
        change: impl FnOnce(&mut Probe, &mut Context<Probe>),
    ) -> Vec<Pixels> {
        read(probe, window, |probe| probe.painted.borrow_mut().clear());
        probe.update(window, change);
        draw(window);
        read(probe, window, |probe| {
            probe
                .painted
                .borrow()
                .iter()
                .filter(|(painted, _)| *painted == key)
                .map(|(_, y)| *y)
                .collect()
        })
    }

    fn scrolled_up(probe: &Entity<Probe>, window: &mut VisualTestContext) -> bool {
        look(probe, window, MessageScrollerState::is_scrolled_up)
    }

    fn rows(probe: &Entity<Probe>, window: &mut VisualTestContext) -> usize {
        look(probe, window, MessageScrollerState::item_count)
    }

    fn unseen(probe: &Entity<Probe>, window: &mut VisualTestContext) -> usize {
        look(probe, window, MessageScrollerState::unseen)
    }

    fn made_in_a_frame(probe: &Entity<Probe>, window: &mut VisualTestContext) -> usize {
        let made = read(probe, window, |probe| probe.made.clone());
        let before = made.get();
        draw(window);
        made.get() - before
    }

    #[gpui::test]
    fn a_frame_makes_the_rows_in_view_and_a_margin_however_many_rows(cx: &mut TestAppContext) {
        let in_view = (HEIGHT / ROW) as usize;
        let margin = (OVERDRAW / ROW) as usize;
        let mut made = Vec::new();
        for rows in [100_u64, 10_000, 100_000] {
            let (probe, mut window) = open(cx, |cx| Probe::new(0..rows, cx));
            // The first frame measures the rows it reaches; later frames make only what is in view.
            let first = made_in_a_frame(&probe, &mut window);
            assert!(
                first <= in_view + margin + 2,
                "{rows} rows: the first frame made {first}"
            );
            made.push(made_in_a_frame(&probe, &mut window));
        }
        assert!(made.iter().all(|&count| count == made[0]), "{made:?}");
        assert!((in_view..=in_view + 1).contains(&made[0]), "{made:?}");
    }

    #[gpui::test]
    fn a_frame_looks_at_the_rows_in_view_for_where_they_are_however_many_rows(
        cx: &mut TestAppContext,
    ) {
        let in_view = (HEIGHT / ROW) as usize;
        let mut marked = Vec::new();
        for rows in [100_u64, 10_000, 100_000] {
            let (_probe, mut window) = open(cx, |cx| Probe::new(0..rows, cx));
            draw(&mut window);
            let before = MARKED.with(Cell::get);
            draw(&mut window);
            marked.push(MARKED.with(Cell::get) - before);
            // A test's frame is drawn in every window open, so this one goes before the next opens.
            window.update(|window, _| window.remove_window());
            window.run_until_parked();
        }
        assert!(marked.iter().all(|&count| count == marked[0]), "{marked:?}");
        assert!((in_view..=in_view + 1).contains(&marked[0]), "{marked:?}");
    }

    #[gpui::test]
    fn the_rows_in_view_are_told_each_time_they_change(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        let seen = read(&probe, &mut window, |probe| Rc::clone(&probe.seen));
        // At the bottom the view shows rows 990 to 999, told after the frame at the window's first size.
        assert_eq!(seen.borrow().last(), Some(&(990..1_000)));
        assert_eq!(
            look(&probe, &mut window, MessageScrollerState::visible_range),
            Some(990..1_000)
        );
        seen.borrow_mut().clear();
        // Frames that show the same rows tell nothing.
        draw(&mut window);
        draw(&mut window);
        assert!(seen.borrow().is_empty());

        // Half a row up: the row above shows in part and counts, and so does the last, in part below the view.
        wheel(&mut window, ROW / 2.);
        assert_eq!(seen.borrow().len(), 1);
        assert_eq!(seen.borrow()[0], 989..1_000);
        // Another half: the last row is out of view.
        wheel(&mut window, ROW / 2.);
        assert_eq!(*seen.borrow(), [989..1_000, 989..999]);

        // A row comes at the end while the view is above it: the rows in view stay, and nothing is told.
        probe.update(&mut window, |probe, cx| probe.append([1_000], cx));
        draw(&mut window);
        assert_eq!(seen.borrow().len(), 2);

        // A jump is told after the frame that shows it.
        act(&probe, &mut window, |state, cx| {
            state.scroll_to_item(500, cx)
        });
        draw(&mut window);
        assert_eq!(seen.borrow().last(), Some(&(500..510)));
    }

    #[gpui::test]
    fn after_a_reset_the_rows_in_view_are_told_again_at_the_same_places(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        let seen = read(&probe, &mut window, |probe| Rc::clone(&probe.seen));
        seen.borrow_mut().clear();
        // As many new rows as before: the view at the bottom shows the same places, of other rows.
        probe.update(&mut window, |probe, cx| {
            *probe.keys.borrow_mut() = (5_000..6_000).collect();
            probe.state.update(cx, |state, cx| state.reset(1_000, cx));
        });
        draw(&mut window);
        assert_eq!(seen.borrow().len(), 1);
        assert_eq!(seen.borrow()[0], 990..1_000);
        assert_eq!(top_of(&mut window, line(5_999)), Some(px(HEIGHT - ROW)));
    }

    #[gpui::test]
    fn a_change_among_the_rows_in_view_tells_them_again_at_the_same_places(
        cx: &mut TestAppContext,
    ) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        let seen = read(&probe, &mut window, |probe| Rc::clone(&probe.seen));
        act(&probe, &mut window, |state, cx| {
            state.scroll_to_item(500, cx)
        });
        draw(&mut window);
        assert_eq!(seen.borrow().last(), Some(&(500..510)));
        let told = seen.borrow().len();

        // Row 505 goes: row 510 comes into view at the bottom, in the same places.
        probe.update(&mut window, |probe, cx| probe.splice(505..506, [], cx));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(510)), Some(px(HEIGHT - ROW)));
        assert_eq!(seen.borrow().len(), told + 1);
        assert_eq!(seen.borrow().last(), Some(&(500..510)));

        // A row comes among them: row 510 goes below the view, in the same places again.
        probe.update(&mut window, |probe, cx| probe.splice(503..503, [2_000], cx));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(510)), None);
        assert_eq!(seen.borrow().len(), told + 2);

        // A row comes at the end, below the view: the rows in view are the same, and nothing is told.
        probe.update(&mut window, |probe, cx| probe.append([2_001], cx));
        draw(&mut window);
        assert_eq!(seen.borrow().len(), told + 2);
    }

    #[gpui::test]
    fn a_reset_to_no_rows_tells_that_none_show(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        let seen = read(&probe, &mut window, |probe| Rc::clone(&probe.seen));
        seen.borrow_mut().clear();
        probe.update(&mut window, |probe, cx| {
            probe.keys.borrow_mut().clear();
            probe.state.update(cx, |state, cx| state.reset(0, cx));
        });
        draw(&mut window);
        assert_eq!(seen.borrow().len(), 1);
        assert_eq!(seen.borrow()[0], 0..0);
        assert_eq!(
            look(&probe, &mut window, MessageScrollerState::visible_range),
            Some(0..0)
        );
    }

    #[gpui::test]
    fn a_row_that_asks_to_be_shown_is_told_where_the_frame_left_it(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        let seen = read(&probe, &mut window, |probe| Rc::clone(&probe.seen));
        act(&probe, &mut window, |state, cx| {
            state.scroll_to_item(500, cx)
        });
        draw(&mut window);
        // Half a row down: rows 500 and 510 show in part.
        wheel(&mut window, -ROW / 2.);
        assert_eq!(seen.borrow().last(), Some(&(500..511)));

        // Row 510 asks to be shown whole, as a text field in it does for its caret: the list lays its rows out again in
        // the same frame, with row 510 at the bottom, and that frame tells the rows it showed. The view stays above the
        // bottom, so nothing else asks for another frame.
        read(&probe, &mut window, |probe| {
            probe.shows_itself.set(Some(510));
        });
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(510)), Some(px(HEIGHT - ROW)));
        assert_eq!(
            look(&probe, &mut window, MessageScrollerState::visible_range),
            Some(501..511)
        );
        assert_eq!(seen.borrow().last(), Some(&(501..511)));
    }

    #[gpui::test]
    fn rows_cut_off_by_what_holds_the_list_are_not_in_view(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx).clipped(HEIGHT / 2.));
        draw(&mut window);
        // The list is 400px tall in a box 200px tall: rows 990 to 994 show, and the five below are cut off.
        assert_eq!(top_of(&mut window, line(999)), Some(px(HEIGHT - ROW)));
        assert_eq!(
            look(&probe, &mut window, MessageScrollerState::visible_range),
            Some(990..995)
        );
    }

    #[gpui::test]
    fn the_head_is_not_among_the_rows_in_view(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..30, cx).with_head());
        act(&probe, &mut window, MessageScrollerState::scroll_to_start);
        draw(&mut window);
        // The head takes the first 40px: rows 0 to 8 show under it.
        assert_eq!(top_of(&mut window, "start".to_owned()), Some(px(0.)));
        assert_eq!(
            look(&probe, &mut window, MessageScrollerState::visible_range),
            Some(0..9)
        );
    }

    #[gpui::test]
    fn a_scroll_notifies_the_state_only_when_it_changes_whether_it_is_scrolled_up(
        cx: &mut TestAppContext,
    ) {
        // What the state said each time it notified: whether it is scrolled up, and whether it follows its tail.
        let told = Rc::new(RefCell::new(Vec::new()));
        let heard = Rc::clone(&told);
        let (probe, mut window) = open(cx, move |cx| {
            let probe = Probe::new(0..1_000, cx);
            cx.observe(&probe.state, move |state, cx| {
                let state = state.read(cx);
                heard
                    .borrow_mut()
                    .push((state.is_scrolled_up(), state.is_following_tail()));
            })
            .detach();
            probe
        });
        // It opens at the bottom, following its tail, as it started: no one is told.
        assert!(told.borrow().is_empty());

        for _ in 0..3 {
            wheel(&mut window, 100.);
        }
        assert_eq!(*told.borrow(), [(true, false)]);
        // Back at the bottom the wheel tells it at once; the list follows its tail again from its next layout, which
        // tells that.
        wheel(&mut window, -10_000.);
        assert_eq!(
            *told.borrow(),
            [(true, false), (false, false), (false, true)]
        );
        draw(&mut window);
        assert_eq!(told.borrow().len(), 3);

        // A move of the state's own notifies once: the frame after it finds what it told.
        act(&probe, &mut window, |state, cx| {
            state.scroll_to_item(500, cx)
        });
        draw(&mut window);
        assert_eq!(told.borrow().len(), 4);
        assert_eq!(told.borrow().last(), Some(&(true, false)));
    }

    #[gpui::test]
    fn dragging_the_scrollbar_up_from_the_bottom_notifies_the_state(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        let state = read(&probe, &mut window, |probe| probe.state.clone());
        let notified = Rc::new(Cell::new(0));
        let count = Rc::clone(&notified);
        let _observing =
            window.update(|_, cx| cx.observe(&state, move |_, _| count.set(count.get() + 1)));
        // The thumb stands at the bottom of the right edge, 4px in. GPUI's list does not run its scroll handler for the
        // scrollbar, so the frame after the drag tells the state.
        let x = px(WIDTH - 7.);
        window.simulate_mouse_down(point(x, px(380.)), MouseButton::Left, Modifiers::default());
        window.simulate_mouse_move(point(x, px(150.)), MouseButton::Left, Modifiers::default());
        window.simulate_mouse_up(point(x, px(150.)), MouseButton::Left, Modifiers::default());
        draw(&mut window);
        assert!(scrolled_up(&probe, &mut window));
        assert_eq!(notified.get(), 1);

        // Frames that show the list where it is tell nothing more.
        draw(&mut window);
        assert_eq!(notified.get(), 1);
    }

    #[gpui::test]
    fn it_follows_new_rows_at_the_bottom_and_stays_put_above_it(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        window.simulate_accessibility_activation();
        assert!(!scrolled_up(&probe, &mut window));
        assert!(look(
            &probe,
            &mut window,
            MessageScrollerState::is_following_tail
        ));
        probe.update(&mut window, |probe, cx| probe.append([1_000], cx));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(HEIGHT - ROW)));
        assert_eq!(unseen(&probe, &mut window), 0);

        // The reader turns the wheel up: the view stays where they left it while rows come.
        wheel(&mut window, 200.);
        assert!(!look(
            &probe,
            &mut window,
            MessageScrollerState::is_following_tail
        ));
        let where_read = top_of(&mut window, line(990)).expect("a row being read");
        probe.update(&mut window, |probe, cx| {
            probe.append([1_001, 1_002, 1_003], cx);
        });
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(990)), Some(where_read));
        assert_eq!(top_of(&mut window, line(1_003)), None);
        assert_eq!(unseen(&probe, &mut window), 3);
        assert!(window.debug_bounds("messages-jump").is_some());
        // Assistive technology is told of the rows that came, in the words of the key.
        assert!(
            test::a11y_tree(&mut window).contains("Status \"3 new\""),
            "{}",
            test::a11y_tree(&mut window)
        );

        // Back at the bottom it follows again, the key goes, and there is nothing more to tell.
        wheel(&mut window, -10_000.);
        assert_eq!(unseen(&probe, &mut window), 0);
        assert_eq!(top_of(&mut window, line(1_003)), Some(px(HEIGHT - ROW)));
        assert!(window.debug_bounds("messages-jump").is_none());
        assert!(!test::a11y_tree(&mut window).contains("3 new"));
    }

    #[gpui::test]
    fn older_rows_leave_the_rows_in_view_where_they_were(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(1_000..2_000, cx));
        wheel(&mut window, 300.);
        let where_read = top_of(&mut window, line(1_985)).expect("a row being read");
        probe.update(&mut window, |probe, cx| probe.prepend(950..1_000, cx));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(1_985)), Some(where_read));
        assert_eq!(rows(&probe, &mut window), 1_050);

        // At the bottom, older rows leave the bottom in view.
        wheel(&mut window, -10_000.);
        probe.update(&mut window, |probe, cx| probe.prepend(900..950, cx));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(1_999)), Some(px(HEIGHT - ROW)));
    }

    #[gpui::test]
    fn the_ends_are_heard_once_each_time_the_view_reaches_them(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..30, cx));
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        // Opening at the bottom is not reaching it.
        assert!(heard.borrow().is_empty());
        wheel(&mut window, 200.);
        assert!(heard.borrow().is_empty());
        to_top(&mut window);
        wheel(&mut window, -10_000.);
        assert_eq!(*heard.borrow(), ["first", "last"]);

        // The state's own moves, as the keys make them, reach the ends as the wheel does.
        act(&probe, &mut window, MessageScrollerState::scroll_to_start);
        draw(&mut window);
        act(&probe, &mut window, MessageScrollerState::scroll_to_end);
        draw(&mut window);
        assert_eq!(*heard.borrow(), ["first", "last", "first", "last"]);
    }

    #[gpui::test]
    fn a_row_keeps_what_it_holds_when_rows_come_before_it_or_go(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(1_000..2_000, cx));
        wheel(&mut window, 300.);
        draw(&mut window);
        let kept = read(&probe, &mut window, |probe| Rc::clone(&probe.kept));
        let where_read = top_of(&mut window, line(1_985)).expect("a row being read");

        // Fifty older rows come before the first, and then the fifty oldest go: the rows in view are the same rows. (The
        // last row, below the view, is measured again at each change, as it carries the room below the rows; a row not
        // drawn keeps no state.)
        let in_view =
            look(&probe, &mut window, MessageScrollerState::visible_range).expect("rows in view");
        let first = 1_000 + in_view.start as u64;
        let last = 1_000 + in_view.end as u64;
        kept.borrow_mut().clear();
        probe.update(&mut window, |probe, cx| probe.prepend(950..1_000, cx));
        draw(&mut window);
        probe.update(&mut window, |probe, cx| probe.drop_first(50, cx));
        draw(&mut window);
        let made_again: Vec<u64> = kept
            .borrow()
            .iter()
            .copied()
            .filter(|key| (first..last).contains(key))
            .collect();
        assert!(
            made_again.is_empty(),
            "rows in view made their state again: {made_again:?}"
        );
        assert_eq!(top_of(&mut window, line(1_985)), Some(where_read));
    }

    #[gpui::test]
    fn a_change_outside_the_rows_changes_nothing(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..30, cx).with_head());
        assert!(!act(&probe, &mut window, |state, cx| state.splice(
            29..31,
            0,
            cx
        )));
        assert!(!act(&probe, &mut window, |state, cx| state
            .remeasure_items(30..31, cx)));
        assert!(!act(&probe, &mut window, |state, cx| state
            .scroll_to_item(30, cx)));
        assert_eq!(rows(&probe, &mut window), 30);
        assert!(act(&probe, &mut window, |state, cx| state
            .remeasure_items(29..30, cx)));
    }

    #[gpui::test]
    fn pages_turn_a_view_at_a_time_and_the_ends_are_a_key_away(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        let page_rows = (HEIGHT * PAGE / ROW) as u64;
        // At the bottom the view starts at row 990. Each page up moves nine rows, the tenth stays in sight.
        for turned in 1..=3 {
            page(&probe, &mut window, true);
            assert_eq!(
                top_of(&mut window, line(990 - turned * page_rows)),
                Some(px(0.))
            );
        }
        assert!(scrolled_up(&probe, &mut window));
        for _ in 0..3 {
            page(&probe, &mut window, false);
        }
        assert!(!scrolled_up(&probe, &mut window));
        assert_eq!(top_of(&mut window, line(999)), Some(px(HEIGHT - ROW)));

        // The start and the end are one key away, and each is heard as reaching it.
        act(&probe, &mut window, MessageScrollerState::scroll_to_start);
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(0)), Some(px(0.)));
        act(&probe, &mut window, MessageScrollerState::scroll_to_end);
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(999)), Some(px(HEIGHT - ROW)));
        // Paging back down to the bottom reached it too.
        assert_eq!(*heard.borrow(), ["last", "first", "last"]);

        assert!(act(&probe, &mut window, |state, cx| state
            .scroll_to_item(500, cx)));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(500)), Some(px(0.)));
        assert!(!act(&probe, &mut window, |state, cx| state
            .scroll_to_item(1_000, cx)));
    }

    #[gpui::test]
    fn rows_that_all_fit_are_at_the_top_and_ask_for_older_ones(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(100..103, cx));
        draw(&mut window);
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        assert_eq!(*heard.borrow(), ["first"]);
        assert!(!scrolled_up(&probe, &mut window));

        // Older rows come and still fit: it asks again. Once they fill the view and it is at the bottom, it waits.
        probe.update(&mut window, |probe, cx| probe.prepend([98, 99], cx));
        draw(&mut window);
        assert_eq!(*heard.borrow(), ["first", "first"]);
        probe.update(&mut window, |probe, cx| probe.prepend(40..98, cx));
        draw(&mut window);
        draw(&mut window);
        assert_eq!(*heard.borrow(), ["first", "first"]);
    }

    #[gpui::test]
    fn a_hook_left_out_of_a_later_frame_runs_no_more(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..30, cx));
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        probe.update(&mut window, |probe, _| probe.listening = false);
        draw(&mut window);
        to_top(&mut window);
        wheel(&mut window, -10_000.);
        assert!(heard.borrow().is_empty(), "{:?}", heard.borrow());
    }

    #[gpui::test]
    fn a_short_page_at_the_top_asks_again_and_a_full_one_does_not(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(100..130, cx));
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        to_top(&mut window);
        assert_eq!(*heard.borrow(), ["first"]);

        // Two older rows come: the view is still at the top, so it asks for more.
        probe.update(&mut window, |probe, cx| probe.prepend([98, 99], cx));
        draw(&mut window);
        assert_eq!(*heard.borrow(), ["first", "first"]);

        // A full page comes: the rows in view stay where they were, now far from the top, so it waits.
        let where_read = top_of(&mut window, line(100));
        probe.update(&mut window, |probe, cx| probe.prepend(68..98, cx));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(100)), where_read);
        assert_eq!(*heard.borrow(), ["first", "first"]);

        // The reader goes on up and reaches the top again: it asks again. An empty page comes, the last: nothing
        // changed, so it does not ask again, however many frames are drawn.
        draw(&mut window);
        to_top(&mut window);
        assert_eq!(*heard.borrow(), ["first", "first", "first"]);
        probe.update(&mut window, |probe, cx| {
            probe.prepend(std::iter::empty(), cx);
        });
        draw(&mut window);
        draw(&mut window);
        assert_eq!(*heard.borrow(), ["first", "first", "first"]);
    }

    #[gpui::test]
    fn the_list_lets_go_of_its_hooks_after_the_frame(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..30, cx));
        draw(&mut window);
        // The probe holds one and this test the other. A hook that holds the view's entity makes no cycle.
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        assert_eq!(Rc::strong_count(&heard), 2);
        to_top(&mut window);
        assert_eq!(*heard.borrow(), ["first"]);
        assert_eq!(Rc::strong_count(&heard), 2);
    }

    #[gpui::test]
    fn a_tall_view_turns_its_whole_page(cx: &mut TestAppContext) {
        let tall = 1_600.;
        let (probe, mut window) = open_at(cx, tall, |cx| Probe::new(0..1_000, cx));
        // At the bottom the view starts at row 960. A page is 0.9 of the view, 36 rows, more than the 1,000px a
        // narrower margin would have measured above.
        let rows_a_page = (tall * PAGE / ROW) as u64;
        assert_eq!(top_of(&mut window, line(960)), Some(px(0.)));
        for turned in 1..=2 {
            page(&probe, &mut window, true);
            assert_eq!(
                top_of(&mut window, line(960 - turned * rows_a_page)),
                Some(px(0.))
            );
        }
        for _ in 0..2 {
            page(&probe, &mut window, false);
        }
        assert!(!scrolled_up(&probe, &mut window));
        assert_eq!(top_of(&mut window, line(999)), Some(px(tall - ROW)));
    }

    #[gpui::test]
    fn a_page_up_in_a_taller_view_stays_in_the_rows_measured_above_it(cx: &mut TestAppContext) {
        let tall = 2_400.;
        let (probe, mut window) = open_at(cx, tall, |cx| Probe::new(0..1_000, cx));
        // The top and then the bottom were in view: the rows near each end are measured, and the rows between, not
        // measured yet, count as nothing. At the bottom the view starts at row 940.
        act(&probe, &mut window, MessageScrollerState::scroll_to_start);
        draw(&mut window);
        act(&probe, &mut window, MessageScrollerState::scroll_to_end);
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(940)), Some(px(0.)));

        // A page is the 2,000px measured above the view, 50 rows, not 0.9 of it, which would land near the top.
        let rows_a_page = (OVERDRAW / ROW) as u64;
        page(&probe, &mut window, true);
        assert_eq!(top_of(&mut window, line(940 - rows_a_page)), Some(px(0.)));

        // A page down goes as far, back to the bottom.
        page(&probe, &mut window, false);
        assert!(!scrolled_up(&probe, &mut window));
        assert_eq!(top_of(&mut window, line(999)), Some(px(tall - ROW)));

        // Above the bottom too: one page up and one down come back to the row they started from.
        assert!(act(&probe, &mut window, |state, cx| state
            .scroll_to_item(500, cx)));
        draw(&mut window);
        page(&probe, &mut window, true);
        assert_eq!(top_of(&mut window, line(500 - rows_a_page)), Some(px(0.)));
        page(&probe, &mut window, false);
        assert_eq!(top_of(&mut window, line(500)), Some(px(0.)));
    }

    #[gpui::test]
    fn pages_turned_before_a_frame_stay_in_the_rows_measured_above_it(cx: &mut TestAppContext) {
        let tall = 1_200.;
        let (probe, mut window) = open_at(cx, tall, |cx| Probe::new(0..1_000, cx));
        act(&probe, &mut window, MessageScrollerState::scroll_to_start);
        draw(&mut window);
        act(&probe, &mut window, MessageScrollerState::scroll_to_end);
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(970)), Some(px(0.)));

        // A key repeats faster than frames come: two pages of 27 rows before one frame would leave the 50 rows measured
        // above the view. The second turns what is left of them, 23 rows.
        act(&probe, &mut window, |state, cx| {
            state.scroll_page_up(cx);
            state.scroll_page_up(cx);
        });
        draw(&mut window);
        let measured = (OVERDRAW / ROW) as u64;
        assert_eq!(top_of(&mut window, line(970 - measured)), Some(px(0.)));

        // The next frame measured the margin above the new place: a page turns 27 rows again.
        page(&probe, &mut window, true);
        let rows_a_page = (tall * PAGE / ROW) as u64;
        assert_eq!(
            top_of(&mut window, line(970 - measured - rows_a_page)),
            Some(px(0.))
        );
    }

    /// #66: a jump moves the view where the last layout measured nothing around it, so a page turned in the same frame
    /// waits for the layout that measures the margin there, and then turns from the place jumped to.
    #[gpui::test]
    fn a_page_turned_in_the_frame_of_a_jump_turns_from_where_it_jumped(cx: &mut TestAppContext) {
        let tall = 1_200.;
        let (probe, mut window) = open_at(cx, tall, |cx| Probe::new(0..1_000, cx));
        act(&probe, &mut window, MessageScrollerState::scroll_to_start);
        draw(&mut window);
        act(&probe, &mut window, MessageScrollerState::scroll_to_end);
        draw(&mut window);

        act(&probe, &mut window, |state, cx| {
            assert!(state.scroll_to_item(500, cx));
            state.scroll_page_up(cx);
        });
        draw(&mut window);
        draw(&mut window);
        let rows_a_page = (tall * PAGE / ROW) as u64;
        assert_eq!(top_of(&mut window, line(500 - rows_a_page)), Some(px(0.)));
    }

    /// #66: the wheel moves the view between layouts too, so a page turned after it goes no farther than what is left of
    /// the margin the last layout measured on that side.
    #[gpui::test]
    fn a_page_turned_after_the_wheel_in_one_frame_stays_in_the_measured_margin(
        cx: &mut TestAppContext,
    ) {
        let tall = 1_200.;
        let (probe, mut window) = open_at(cx, tall, |cx| Probe::new(0..1_000, cx));
        act(&probe, &mut window, MessageScrollerState::scroll_to_start);
        draw(&mut window);
        act(&probe, &mut window, MessageScrollerState::scroll_to_end);
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(970)), Some(px(0.)));

        // 1,500px of wheel and then a page, before one frame: the page turns the 500px left of the 2,000px measured.
        let wheeled = ScrollEvent {
            position: point(px(WIDTH / 2.), px(tall / 2.)),
            ..wheel_event(1_500.)
        };
        window.update(|window, cx| {
            window.dispatch_event(wheeled.to_platform_input(), cx);
            let state = probe.read(cx).state.clone();
            state.update(cx, MessageScrollerState::scroll_page_up);
        });
        draw(&mut window);
        let measured = (OVERDRAW / ROW) as u64;
        assert_eq!(top_of(&mut window, line(970 - measured)), Some(px(0.)));
    }

    /// #66: GPUI's list turns the wheel from where its last frame drew the view, over rows it counts by the sizes it
    /// knows, so the wheel turned past the margin in one frame would land far along the list. It stops at the margin.
    #[gpui::test]
    fn the_wheel_turned_past_the_measured_margin_in_one_frame_stops_at_its_edge(
        cx: &mut TestAppContext,
    ) {
        let tall = 1_200.;
        let (probe, mut window) = open_at(cx, tall, |cx| Probe::new(0..1_000, cx));
        act(&probe, &mut window, MessageScrollerState::scroll_to_start);
        draw(&mut window);
        act(&probe, &mut window, MessageScrollerState::scroll_to_end);
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(970)), Some(px(0.)));

        // Two turns of 1,500px before one frame: 3,000px, past the 2,000px measured above the view.
        let wheeled = ScrollEvent {
            position: point(px(WIDTH / 2.), px(tall / 2.)),
            ..wheel_event(1_500.)
        };
        window.update(|window, cx| {
            window.dispatch_event(wheeled.clone().to_platform_input(), cx);
            window.dispatch_event(wheeled.to_platform_input(), cx);
        });
        draw(&mut window);
        let measured = (OVERDRAW / ROW) as u64;
        assert_eq!(top_of(&mut window, line(970 - measured)), Some(px(0.)));

        // The next frame measured the margin there: the wheel goes on from it, forty rows.
        wheel(&mut window, 1_600.);
        assert_eq!(top_of(&mut window, line(970 - measured - 40)), Some(px(0.)));
    }

    /// #66: pages turned after a jump turn after the list's next layout, which asks for the frame that shows them.
    #[gpui::test]
    fn pages_turned_after_a_jump_show_without_the_app_asking_for_a_frame(cx: &mut TestAppContext) {
        let tall = 1_200.;
        let (probe, mut window) = open_at(cx, tall, |cx| Probe::new(0..1_000, cx));
        act(&probe, &mut window, MessageScrollerState::scroll_to_start);
        draw(&mut window);
        act(&probe, &mut window, MessageScrollerState::scroll_to_end);
        draw(&mut window);

        act(&probe, &mut window, |state, cx| {
            assert!(state.scroll_to_item(500, cx));
            state.scroll_page_up(cx);
        });
        window.run_until_parked();
        let rows_a_page = (tall * PAGE / ROW) as u64;
        assert_eq!(top_of(&mut window, line(500 - rows_a_page)), Some(px(0.)));
    }

    #[gpui::test]
    fn a_page_down_a_fraction_short_of_the_bottom_reaches_it(cx: &mut TestAppContext) {
        // A trackpad leaves the view at any fraction of a pixel: here 360.75px above the bottom. A page is 360px, so
        // one down ends three quarters of a pixel short of it.
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        wheel(&mut window, 360.75);
        assert!(scrolled_up(&probe, &mut window));

        // That is the bottom: the view goes there and follows a new row.
        page(&probe, &mut window, false);
        assert!(!scrolled_up(&probe, &mut window));
        probe.update(&mut window, |probe, cx| probe.append([1_000], cx));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(HEIGHT - ROW)));
    }

    #[gpui::test]
    fn a_page_up_and_one_down_from_the_bottom_of_an_inset_list_come_back_to_it(
        cx: &mut TestAppContext,
    ) {
        let inset = 20.;
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx).with_inset(inset));
        // At the bottom the rows stand the inset off both ends: row 991 at the top, the last at the bottom.
        assert_eq!(
            top_of(&mut window, line(999)),
            Some(px(HEIGHT - inset - ROW))
        );
        assert_eq!(top_of(&mut window, line(991)), Some(px(inset)));

        // A page moves the rows 0.9 of the view, nine rows, no farther for the room below them.
        page(&probe, &mut window, true);
        assert_eq!(top_of(&mut window, line(982)), Some(px(inset)));
        assert!(scrolled_up(&probe, &mut window));

        // One page down is back at the bottom, following new rows. The new last row carries the room below the rows,
        // and the row before it no longer does.
        page(&probe, &mut window, false);
        assert!(!scrolled_up(&probe, &mut window));
        assert_eq!(
            top_of(&mut window, line(999)),
            Some(px(HEIGHT - inset - ROW))
        );
        probe.update(&mut window, |probe, cx| probe.append([1_000], cx));
        draw(&mut window);
        assert_eq!(
            top_of(&mut window, line(1_000)),
            Some(px(HEIGHT - inset - ROW))
        );
        assert_eq!(
            top_of(&mut window, line(999)),
            Some(px(HEIGHT - inset - 2. * ROW))
        );
    }

    /// Older rows that come while the top of an inset list is in view leave the rows in view where they were, wherever
    /// the view's top is: in the room above the rows, at their top, or past it; and however many come, even one shorter
    /// than the room. The room goes to the new first row.
    #[gpui::test]
    fn older_rows_at_the_top_of_an_inset_list_leave_the_rows_in_view_where_they_were(
        cx: &mut TestAppContext,
    ) {
        for inset in [20., 50.] {
            for added in [1, 50] {
                for down in [0., 5., 30.] {
                    let (probe, mut window) =
                        open(cx, |cx| Probe::new(1_000..1_030, cx).with_inset(inset));
                    to_top(&mut window);
                    if down > 0. {
                        wheel(&mut window, -down);
                    }
                    let before = [1_000, 1_001].map(|key| top_of(&mut window, line(key)));
                    assert_eq!(before[1], Some(px(inset + ROW - down)));

                    // Every frame from the change on, the one before the room moves and the one after, draws the
                    // rows in view where they were.
                    let first = 1_000 - added;
                    let painted = painted_through(&probe, &mut window, 1_000, |probe, cx| {
                        probe.prepend(first..1_000, cx);
                    });
                    let case = format!("{added} rows, {inset}px room, {down}px down");
                    assert!(painted.len() >= 2, "{case}: {painted:?}");
                    assert!(
                        painted.iter().all(|y| Some(*y) == before[0]),
                        "{case}: {painted:?}"
                    );
                    let after = [1_000, 1_001].map(|key| top_of(&mut window, line(key)));
                    assert_eq!(after, before, "{case}");

                    to_top(&mut window);
                    assert_eq!(top_of(&mut window, line(first)), Some(px(inset)));
                    assert_eq!(top_of(&mut window, line(first + 1)), Some(px(inset + ROW)));
                }
            }
        }
    }

    /// Rows taken from the front of an inset list, or put in place of its first rows, leave the rows in view where they
    /// were: the room above the rows goes to the row that is first now, even the one the view's top is in.
    #[gpui::test]
    fn a_change_at_the_front_of_an_inset_list_leaves_the_rows_in_view_where_they_were(
        cx: &mut TestAppContext,
    ) {
        let inset = 20.;
        let (probe, mut window) = open(cx, |cx| Probe::new(1_000..1_030, cx).with_inset(inset));
        to_top(&mut window);
        // The view's top is 10px into row 1002, which is first once the two before it go.
        wheel(&mut window, -(2. * ROW + inset + 10.));
        assert_eq!(top_of(&mut window, line(1_002)), Some(px(-10.)));
        let painted = painted_through(&probe, &mut window, 1_002, |probe, cx| {
            probe.drop_first(2, cx);
        });
        assert!(painted.len() >= 2, "{painted:?}");
        assert!(painted.iter().all(|y| *y == px(-10.)), "{painted:?}");
        assert_eq!(top_of(&mut window, line(1_002)), Some(px(-10.)));
        assert_eq!(top_of(&mut window, line(1_003)), Some(px(ROW - 10.)));

        // Three rows in place of the first two, which are above the view: its top is 10px into row 1004.
        wheel(&mut window, -2. * ROW);
        assert_eq!(top_of(&mut window, line(1_005)), Some(px(ROW - 10.)));
        probe.update(&mut window, |probe, cx| {
            probe.splice(0..2, [900, 901, 902], cx);
        });
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(1_004)), Some(px(-10.)));
        assert_eq!(top_of(&mut window, line(1_005)), Some(px(ROW - 10.)));

        to_top(&mut window);
        assert_eq!(top_of(&mut window, line(900)), Some(px(inset)));
    }

    #[gpui::test]
    fn the_head_stands_before_the_first_row_and_is_not_counted(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(1_000..1_030, cx));
        to_top(&mut window);
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(0.)));

        // The head comes while the view is at the very top: it shows, and the rows move down for it.
        probe.update(&mut window, |probe, _| probe.head = true);
        draw(&mut window);
        assert_eq!(top_of(&mut window, "start".to_owned()), Some(px(0.)));
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(ROW)));
        assert_eq!(rows(&probe, &mut window), 30);

        // Older rows go after the head, which stays first.
        probe.update(&mut window, |probe, cx| probe.prepend([999], cx));
        to_top(&mut window);
        assert_eq!(top_of(&mut window, "start".to_owned()), Some(px(0.)));
        assert_eq!(top_of(&mut window, line(999)), Some(px(ROW)));

        // Taken away, the rows are as before.
        probe.update(&mut window, |probe, _| probe.head = false);
        to_top(&mut window);
        assert_eq!(top_of(&mut window, "start".to_owned()), None);
        assert_eq!(rows(&probe, &mut window), 31);
    }

    /// The head of an inset list carries the room above the rows: it comes at the very top with the room above it, and
    /// going while the view is past it, it leaves the rows in view where they were.
    #[gpui::test]
    fn the_head_of_an_inset_list_carries_the_room_above_the_rows(cx: &mut TestAppContext) {
        let inset = 20.;
        let (probe, mut window) = open(cx, |cx| Probe::new(1_000..1_030, cx).with_inset(inset));
        to_top(&mut window);
        probe.update(&mut window, |probe, _| probe.head = true);
        draw(&mut window);
        assert_eq!(top_of(&mut window, "start".to_owned()), Some(px(inset)));
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(inset + ROW)));

        // The view's top is 10px into row 1000, which is first once the head goes.
        wheel(&mut window, -(inset + ROW + 10.));
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(-10.)));
        let painted = painted_through(&probe, &mut window, 1_000, |probe, cx| {
            probe.head = false;
            cx.notify();
        });
        assert!(painted.len() >= 2, "{painted:?}");
        assert!(painted.iter().all(|y| *y == px(-10.)), "{painted:?}");
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(-10.)));
        assert_eq!(top_of(&mut window, line(1_001)), Some(px(ROW - 10.)));
        to_top(&mut window);
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(inset)));
    }

    #[gpui::test]
    fn a_reset_goes_to_the_bottom_and_forgets_what_came_unseen(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        wheel(&mut window, 400.);
        probe.update(&mut window, |probe, cx| probe.append([1_000, 1_001], cx));
        draw(&mut window);
        assert_eq!(unseen(&probe, &mut window), 2);
        probe.update(&mut window, |probe, cx| {
            *probe.keys.borrow_mut() = (5_000..5_040).collect();
            probe.state.update(cx, |state, cx| state.reset(40, cx));
        });
        draw(&mut window);
        assert_eq!(unseen(&probe, &mut window), 0);
        assert!(look(
            &probe,
            &mut window,
            MessageScrollerState::is_following_tail
        ));
        assert_eq!(top_of(&mut window, line(5_039)), Some(px(HEIGHT - ROW)));
    }

    #[gpui::test]
    fn rows_taken_from_those_that_came_unseen_are_counted_no_more(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        window.simulate_accessibility_activation();
        wheel(&mut window, 200.);
        probe.update(&mut window, |probe, cx| probe.append(1_000..1_005, cx));
        draw(&mut window);
        assert_eq!(unseen(&probe, &mut window), 5);

        // The last three go: two are left to tell of, and assistive technology hears so.
        probe.update(&mut window, |probe, cx| probe.splice(1_002..1_005, [], cx));
        draw(&mut window);
        assert_eq!(unseen(&probe, &mut window), 2);
        assert!(
            test::a11y_tree(&mut window).contains("Status \"2 new\""),
            "{}",
            test::a11y_tree(&mut window)
        );

        // One of them changes in place, and a row far above goes: still two.
        probe.update(&mut window, |probe, cx| {
            probe.splice(1_001..1_002, [3_000], cx);
            probe.splice(10..11, [], cx);
        });
        draw(&mut window);
        assert_eq!(unseen(&probe, &mut window), 2);

        // The two go: none is left, and the key to the bottom goes.
        probe.update(&mut window, |probe, cx| probe.splice(999..1_001, [], cx));
        draw(&mut window);
        assert_eq!(unseen(&probe, &mut window), 0);
        assert!(window.debug_bounds("messages-jump").is_none());
    }

    #[gpui::test]
    fn the_key_to_the_bottom_goes_there_and_runs_its_hook(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, |cx| Probe::new(0..1_000, cx));
        wheel(&mut window, 200.);
        probe.update(&mut window, |probe, cx| probe.append([1_000, 1_001], cx));
        draw(&mut window);
        let key = window
            .debug_bounds("messages-jump")
            .expect("the key to the bottom");
        window.simulate_click(key.center(), Modifiers::default());
        draw(&mut window);
        assert!(!scrolled_up(&probe, &mut window));
        assert_eq!(top_of(&mut window, line(1_001)), Some(px(HEIGHT - ROW)));
        assert_eq!(read(&probe, &mut window, |probe| probe.pressed.get()), 1);
        assert!(window.debug_bounds("messages-jump").is_none());
    }

    /// What makes a state's probe.
    type Make = fn(&mut App) -> Probe;

    /// Each state by its name: few rows sitting at the bottom, a long list at its bottom, a long list read above its
    /// bottom while rows came, and a long list read at its top under its head.
    fn states() -> [(&'static str, Make); 4] {
        [
            ("few", |cx| Probe::new(0..3, cx)),
            ("bottom", |cx| Probe::new(0..200, cx)),
            ("away", |cx| Probe::new(0..200, cx)),
            ("start", |cx| Probe::new(0..200, cx).with_head()),
        ]
    }

    /// What happens to each state after it opens: how far the wheel turns, and the rows that come at the end. The view
    /// at the start is taken to the top at once, as a key does.
    fn moves(name: &str) -> (f32, &'static [u64]) {
        match name {
            "away" => (120., &[200, 201]),
            _ => (0., &[]),
        }
    }

    const BOXES: [&str; 7] = [
        "messages",
        "start",
        "line-0",
        "line-2",
        "line-199",
        "line-201",
        "messages-jump",
    ];

    #[gpui::test]
    fn each_state_keeps_its_tree_and_boxes(cx: &mut TestAppContext) {
        for (name, make) in states() {
            let (view, mut window) = open(cx, make);
            window.simulate_accessibility_activation();
            let (dy, rows) = moves(name);
            if dy != 0. {
                wheel(&mut window, dy);
            }
            view.update(&mut window, |probe, cx| {
                probe.append(rows.iter().copied(), cx);
                if name == "start" {
                    probe
                        .state
                        .update(cx, MessageScrollerState::scroll_to_start);
                }
            });
            draw(&mut window);
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(&mut window, &BOXES)
                )
            );
        }
    }

    #[test]
    fn each_state_keeps_its_scene() {
        for (name, make) in states() {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            let made: Rc<RefCell<Option<Entity<Probe>>>> = Rc::new(RefCell::new(None));
            let kept = Rc::clone(&made);
            let drawn = scene.draw_after(
                size(px(WIDTH), px(HEIGHT)),
                move |_, cx| {
                    let view = cx.new(|cx| make(cx));
                    *kept.borrow_mut() = Some(view.clone());
                    view
                },
                |window, cx| {
                    let (dy, rows) = moves(name);
                    if dy != 0. {
                        window.dispatch_event(wheel_event(dy).to_platform_input(), cx);
                    }
                    if let Some(view) = made.borrow().as_ref() {
                        view.update(cx, |probe, cx| {
                            probe.append(rows.iter().copied(), cx);
                            if name == "start" {
                                probe
                                    .state
                                    .update(cx, MessageScrollerState::scroll_to_start);
                            }
                        });
                    }
                },
            );
            insta::assert_snapshot!(format!("scene_{name}"), drawn);
        }
    }
}
