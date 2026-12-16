//! What a long list that starts at the bottom keeps between frames, as a conversation does: GPUI Kit's
//! `MessageScrollerState`. saseon's `message_scroller::MessageScroller` draws it.
//!
//! The app makes a [`MessageScrollerState`] entity for each list, keeps it, and tells it each change with GPUI Kit's
//! methods ([`MessageScrollerState::append`], [`MessageScrollerState::prepend`], [`MessageScrollerState::splice`],
//! [`MessageScrollerState::remeasure_items`], [`MessageScrollerState::reset`]); the list never rebuilds its rows. How the
//! state keeps GPUI's `list`, following its tail and holding the rows in view in place when rows come before them, is
//! Kit's own, from `saseon-kit`. The list is aligned to the bottom. Where the view is, at the top, between or at the
//! bottom, and which rows it shows, are read from the list after each frame's layout, so the wheel, the scrollbar, the
//! keys and the state's own moves reach the ends the same way.

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use gpui::{App, Context, ListAlignment, ListOffset, Pixels, point, px};
use saseon_kit::message_scroller::MessageScrollerList;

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
#[doc(hidden)]
pub const OVERDRAW: f32 = 2_000.;
/// How much of the view a page turn moves: the rest stays in sight, so the reader sees where they were.
#[doc(hidden)]
pub const PAGE: f32 = 0.9;
/// How many rows from the first one the top of the view counts as at the top, so older rows are asked for a little
/// before the reader runs out of them.
const NEAR_FIRST: usize = 5;
/// The list's first item, which is no row: the head, if there is one, and the room above the rows
/// (`saseon::message_scroller::MessageScroller::inset`). The rows come after it, so rows put before the first one change no row's room, and the
/// rows in view stay where they are.
#[doc(hidden)]
pub const LEAD: usize = 1;

/// The rows a frame showed so far, the first and the last.
#[doc(hidden)]
pub type Shown = Rc<Cell<Option<(usize, usize)>>>;
/// A row the view is to stand above by so much, from its top, when the row is next placed
/// ([`MessageScrollerState::splice`]).
#[doc(hidden)]
pub type Lift = Rc<Cell<Option<(usize, Pixels)>>>;

/// What a frame's layout found of the ends ([`MessageScrollerState::reached`]).
#[doc(hidden)]
#[non_exhaustive]
pub struct Reached {
    /// Whether the view has just come to the first row.
    pub first: bool,
    /// Whether it has just come back to the bottom.
    pub last: bool,
    /// Whether pages turned after a jump turned now, so the view needs another frame.
    pub again: bool,
}

/// What a `saseon::message_scroller::MessageScroller` keeps between frames: its rows' sizes, where it is scrolled to, how many rows came at the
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
    /// What the list's first item held when last drawn: the head or not, and the room above the rows.
    lead: Cell<Option<(bool, Pixels)>>,
    /// The row that is to keep its place after rows came before it while the view showed the room above the rows, and
    /// how far below the top of the view its top stood. The row asks the list to show that much above it as the list
    /// places it, and the list measures the rows that came there in the same frame.
    lift: Lift,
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
        let list = MessageScrollerList::new(
            item_count + LEAD,
            ListAlignment::Bottom,
            px(OVERDRAW),
            on_scroll,
        );
        // What it starts as is not a change.
        list.scrolled_changed();
        Self {
            list,
            unseen: Cell::new(0),
            at_first: Cell::new(false),
            at_last: Cell::new(true),
            lead: Cell::new(None),
            lift: Rc::new(Cell::new(None)),
            laid: Cell::new(px(0.)),
            jumped: Cell::new(false),
            queued: Cell::new(0),
            visible: RefCell::new(None),
        }
    }

    /// How many rows the list holds, not counting its head.
    pub fn item_count(&self) -> usize {
        self.list.item_count() - LEAD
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
    /// tells them (`saseon::message_scroller::MessageScroller::on_visible_range_change`) even at the same places, or that none show. It counts
    /// as a jump ([`Self::scroll_page_up`]).
    pub fn reset(&mut self, item_count: usize, cx: &mut Context<Self>) {
        self.list.reset(item_count + LEAD);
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
    /// from those are counted no more. Rows that come before the first one let `saseon::message_scroller::MessageScroller::on_reach_first` run
    /// again if the view is still near the top, so a short page of older rows asks for the next, and an empty one does
    /// not. A change among the rows in view or before them moves them or puts others in their places, so the next frame
    /// tells the rows in view (`saseon::message_scroller::MessageScroller::on_visible_range_change`) even at the same places.
    pub fn splice(
        &mut self,
        old_range: Range<usize>,
        count: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        let rows = self.item_count();
        let before_first = old_range.start == 0 && count > old_range.len();
        let scrolled_up = self.is_scrolled_up();
        let list_state = self.list.list_state();
        let top = list_state.logical_scroll_top();
        // The view shows the room above the rows, the list's first item, which stays first: the rows that come go after
        // it, so the first row in view has to be held in its place.
        let held = (old_range == (0..0)
            && count > 0
            && top.item_ix < LEAD
            && list_state.max_offset_for_scrollbar().y > px(0.))
        .then(|| {
            list_state
                .bounds_for_item(0)
                .map_or(px(0.), |lead| lead.size.height)
                - top.offset_in_item
        });
        if !self
            .list
            .splice(old_range.start + LEAD..old_range.end + LEAD, count)
        {
            return false;
        }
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
        if let Some(lift) = held {
            let row = LEAD + count;
            self.list.list_state().scroll_to(ListOffset {
                item_ix: row,
                offset_in_item: px(0.),
            });
            if lift > px(0.) {
                self.lift.set(Some((row, lift)));
            }
        }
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
        if !self
            .list
            .remeasure_items(range.start + LEAD..range.end + LEAD)
        {
            return false;
        }
        self.notify(cx);
        true
    }

    /// Puts the top of the row at `index` at the top of the view and returns `true`, if the list holds it; otherwise
    /// `false`. It counts as a jump ([`Self::scroll_page_up`]).
    pub fn scroll_to_item(&mut self, index: usize, cx: &mut Context<Self>) -> bool {
        if !self.list.scroll_to_item(index + LEAD) {
            return false;
        }
        self.jumped.set(true);
        self.notify(cx);
        true
    }

    /// Takes the view to the bottom, where it follows new rows again, and forgets the rows that came unseen. It counts as
    /// coming back to the bottom, so `saseon::message_scroller::MessageScroller::on_reach_last` runs after the next frame, and as a jump
    /// ([`Self::scroll_page_up`]).
    pub fn scroll_to_end(&mut self, cx: &mut Context<Self>) {
        self.go_to_end();
        self.jumped.set(true);
        self.notify(cx);
    }

    /// Takes the view to the very top, the head if there is one. It counts as reaching the first row, so
    /// `saseon::message_scroller::MessageScroller::on_reach_first` runs after the next frame, and as a jump ([`Self::scroll_page_up`]).
    pub fn scroll_to_start(&mut self, cx: &mut Context<Self>) {
        self.list.list_state().scroll_to(ListOffset::default());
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

    /// Notes what the list's first item holds this frame, the head or not and the room above the rows, and has it
    /// measured again when that changed. The view stays where it is, so a head that comes while the view is at the very
    /// top shows.
    #[doc(hidden)]
    pub fn lead(&self, head: bool, room: Pixels) {
        let now = Some((head, room));
        if self
            .lead
            .replace(now)
            .is_some_and(|before| Some(before) != now)
        {
            // At the very top the view may stand on the first row, past a first item of no height.
            let at_top = !self.at_bottom() && self.top() <= px(0.);
            self.list.remeasure_items(0..LEAD);
            if at_top {
                self.list.list_state().scroll_to(ListOffset::default());
            }
        }
    }

    /// Notes which ends the view is at, after a frame's layout, and says which of them, the first and the last, it has
    /// just reached. Rows that all fit in the view are at the top as well as at the bottom, so a short list asks for
    /// older rows too.
    ///
    /// The layout measured a margin around the view, where the pages turned until the next one may go. Pages turned
    /// after a jump waited for it, and turn now; it says whether they did, as the frame then drew the view where it
    /// jumped to, and the view needs another.
    #[doc(hidden)]
    pub fn reached(&self) -> Reached {
        self.lift.set(None);
        self.laid.set(self.top());
        let list_state = self.list.list_state();
        let count = list_state.item_count();
        let top = list_state.logical_scroll_top().item_ix;
        let fits = self.item_count() > 0
            && list_state.viewport_bounds().size.height > px(0.)
            && list_state.max_offset_for_scrollbar().y <= px(0.);
        let at_last = top >= count;
        let at_first = fits || !at_last && top < LEAD + NEAR_FIRST;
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
    #[doc(hidden)]
    pub fn see(&self, shown: Option<(usize, usize)>) -> Option<Range<usize>> {
        let seen = shown.map_or(0..0, |(first, last)| first..last + 1);
        if self.visible.borrow().as_ref() == Some(&seen) {
            return None;
        }
        self.visible.replace(Some(seen.clone()));
        Some(seen)
    }

    /// GPUI's list state the view draws: the view's side of the state, for saseon's `MessageScroller`.
    #[doc(hidden)]
    pub fn list_state(&self) -> &gpui::ListState {
        self.list.list_state()
    }

    /// Whether the list scrolled since it last said: the view's side of the state.
    #[doc(hidden)]
    pub fn scrolled_changed(&self) -> bool {
        self.list.scrolled_changed()
    }

    /// The row the view is to keep in place as rows come before it: the view's side of the state.
    #[doc(hidden)]
    pub fn lift(&self) -> Lift {
        Rc::clone(&self.lift)
    }
}
