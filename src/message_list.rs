//! A long list that starts at the bottom, as a conversation does. It draws only the rows in view and measures a margin
//! above and below them, however many rows it has, and follows new rows only while it is at the bottom.
//!
//! The app holds a [`MessageListState`] and tells it what changed with [`ListChange`]; the list never rebuilds its rows.
//! It stands on GPUI's `list`, aligned to the bottom. Where the view is, at the top, between or at the bottom, is read
//! from the list after each frame's layout, so a wheel, the keys and the state's own moves reach the ends the same way.
//! Each row goes by a key the app gives it, so what the row keeps (focus, its place for assistive technology) stays
//! with it when rows come before it or go.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ListAlignment, ListOffset,
    ListState, ParentElement as _, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, list, point,
    prelude::FluentBuilder as _, px,
};

use crate::Sizable as _;
use crate::button::Button;

/// How far above and below the view rows are measured, so a scroll does not show them coming in. A row in the margin is
/// made and laid out, not painted. Its size is kept, so a later frame lays out only the rows in view and the margin's
/// rows it has not measured, until the list's width changes: GPUI then drops every size it kept, and the frame lays out
/// the whole margin again. So each frame of a window resize, or of a sidebar opening, measures the margin anew: in a
/// 400px view of a long list of rows 40px tall it makes 60 rows at the bottom and 110 in the middle, where a 1,000px
/// margin made 35 and 60, and a frame with no change makes 10. Shorter rows make more.
///
/// A page is no longer than the margin (`turn_page`), so a view up to 2,222px tall turns 0.9 of itself, and a taller
/// one 2,000px. The pages turned and the wheel turned until the list's next layout go no farther than it together.
const OVERDRAW: f32 = 2_000.;
/// How much of the view a page turn moves: the rest stays in sight, so the reader sees where they were.
const PAGE: f32 = 0.9;
/// How far the key to the newest rows stands above the bottom of the list.
const JUMP_INSET: f32 = 12.;
/// How many rows from the first one the top of the view counts as at the top, so older rows are asked for a little
/// before the reader runs out of them.
const NEAR_FIRST: usize = 5;

/// What changed in the rows of a [`MessageList`], at the places its state held before the change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListChange {
    /// `count` rows came after the last one.
    Appended(usize),
    /// `count` rows came before the first one, such as older rows read on demand. The rows in view stay where they are.
    Prepended(usize),
    /// `count` rows came in before the row at `at`.
    Inserted {
        /// The row the new ones go before.
        at: usize,
        /// How many came.
        count: usize,
    },
    /// The `count` rows from `at` changed in place and are measured again.
    Changed {
        /// The first row that changed.
        at: usize,
        /// How many changed.
        count: usize,
    },
    /// The `count` rows from `at` went.
    Removed {
        /// The first row that went.
        at: usize,
        /// How many went.
        count: usize,
    },
    /// Every row changed: there are now this many, and the view goes to the bottom.
    Reset(usize),
}

type Hook = Rc<dyn Fn(&mut Window, &mut App)>;

struct Shared {
    /// Rows that came at the end while the view was away from it.
    unseen: Cell<usize>,
    /// Whether the last frame found the view at the top: within a few rows of the first, or all rows in view.
    at_first: Cell<bool>,
    /// Whether the last frame found the view at the bottom.
    at_last: Cell<bool>,
    /// Whether the list's first item is the head rather than a row.
    head: Cell<bool>,
    /// The room the list leaves above and below its rows together, which scrolls with them: the bottom is that much
    /// lower than the rows' end.
    pad: Cell<Pixels>,
    /// How far from the top of the rows the last layout put the top of the view, which it measured the margin around.
    laid: Cell<Pixels>,
    /// Whether the view has jumped since the last layout ([`MessageListState::scroll_to_end`],
    /// [`MessageListState::scroll_to_start`], [`MessageListState::scroll_to_item`], a reset): to where that layout
    /// measured no margin.
    jumped: Cell<bool>,
    /// The pages turned while the view had jumped, down positive, which the next layout turns.
    queued: Cell<i32>,
}

/// What a [`MessageList`] keeps between frames: its rows' sizes, where it is scrolled to, and how many rows came at the
/// end while it was scrolled away. The app makes one per list, keeps it and tells it every change.
///
/// Neither a change nor a move asks for a frame: the view that holds the state asks after it (`cx.notify()`), as after
/// any change of its own. It keeps none of the list's hooks, so a hook may hold that view.
#[derive(Clone)]
pub struct MessageListState {
    list: ListState,
    shared: Rc<Shared>,
}

impl MessageListState {
    /// A list of `count` rows, in view from the bottom.
    pub fn new(count: usize) -> Self {
        Self {
            list: ListState::new(count, ListAlignment::Bottom, px(OVERDRAW)),
            shared: Rc::new(Shared {
                unseen: Cell::new(0),
                at_first: Cell::new(false),
                at_last: Cell::new(true),
                head: Cell::new(false),
                pad: Cell::new(px(0.)),
                laid: Cell::new(px(0.)),
                jumped: Cell::new(false),
                queued: Cell::new(0),
            }),
        }
    }

    /// Takes in one change to the rows. Only the rows it names are laid out again.
    pub fn apply(&self, change: ListChange) {
        let head = usize::from(self.shared.head.get());
        let items = self.list.item_count();
        let place = |at: usize| (at + head).min(items);
        match change {
            ListChange::Appended(added) => {
                if self.is_scrolled_up() {
                    self.shared.unseen.set(self.shared.unseen.get() + added);
                }
                self.list.splice(items..items, added);
            }
            ListChange::Prepended(added) => {
                // A view still near the top after a short page asks again on the next frame; after an empty page,
                // the last, nothing changed and it does not.
                if added > 0 {
                    self.list.splice(head..head, added);
                    self.shared.at_first.set(false);
                }
            }
            ListChange::Inserted { at, count: added } => {
                let at = place(at);
                self.list.splice(at..at, added);
            }
            ListChange::Changed { at, count: changed } => {
                let at = place(at);
                self.list.remeasure_items(at..(at + changed).min(items));
            }
            ListChange::Removed { at, count: gone } => {
                let at = place(at);
                self.list.splice(at..(at + gone).min(items), 0);
            }
            ListChange::Reset(rows) => {
                self.list.reset(rows + head);
                self.shared.jumped.set(true);
                self.shared.unseen.set(0);
                self.shared.at_first.set(false);
                self.shared.at_last.set(true);
            }
        }
    }

    /// How many rows the list holds, not counting its head.
    pub fn item_count(&self) -> usize {
        self.list.item_count() - self.head()
    }

    /// Whether the reader has scrolled away from the bottom, where the list follows new rows. A list too short to scroll
    /// is never scrolled up.
    pub fn is_scrolled_up(&self) -> bool {
        self.list.logical_scroll_top().item_ix < self.list.item_count()
            && self.list.max_offset_for_scrollbar().y > px(0.)
    }

    /// How many rows came after the last one ([`ListChange::Appended`]) while the reader was scrolled up. Rows put in
    /// between ([`ListChange::Inserted`]), changed or taken away are not counted. Back at the bottom, none.
    pub fn unseen(&self) -> usize {
        if self.is_scrolled_up() {
            self.shared.unseen.get()
        } else {
            0
        }
    }

    /// Takes the view to the bottom, where it follows new rows again. It counts as coming back to the bottom: the hook
    /// of [`MessageList::on_reach_last`] runs after the next frame.
    pub fn scroll_to_end(&self) {
        self.go_to_end();
        self.shared.jumped.set(true);
    }

    /// Takes the view to the very top, the head if there is one. It counts as reaching the first row: the hook of
    /// [`MessageList::on_reach_first`] runs after the next frame.
    pub fn scroll_to_start(&self) {
        self.list.scroll_to(ListOffset::default());
        self.shared.jumped.set(true);
    }

    /// Puts the top of row `row` at the top of the view, if the list holds it.
    pub fn scroll_to_item(&self, row: usize) -> bool {
        if row >= self.item_count() {
            return false;
        }
        self.list.scroll_to(ListOffset {
            item_ix: row + self.head(),
            offset_in_item: px(0.),
        });
        self.shared.jumped.set(true);
        true
    }

    /// Turns a page up: the view moves up 0.9 of its height, and the rows at its top go to its bottom. A page is at most
    /// 2,000px, the margin the list measures above the view, so a view taller than 2,222px moves 2,000px, and the pages
    /// and the wheel turned until the list's next layout go no farther than that together. Near the top it stops there.
    ///
    /// After a jump ([`Self::scroll_to_end`], [`Self::scroll_to_start`], [`Self::scroll_to_item`]) the page waits for
    /// the list's next layout, which measures the margin where the view jumped to, and turns from there; the list then
    /// asks for one more frame. While the list is not laid out, as when it is hidden or its view's last frame is used
    /// again, the page waits with it.
    pub fn scroll_page_up(&self) {
        self.turn_page(-1);
    }

    /// Turns a page down: the view moves down as far as a page up moves it up, so away from the top one up and one down
    /// come back. At the bottom it follows new rows again.
    pub fn scroll_page_down(&self) {
        self.turn_page(1);
    }

    /// Moves the view by a page in `direction` (-1 up, 1 down) from where it is.
    ///
    /// GPUI counts a row it has not measured as 0px, so a goal above the rows measured around the view would land among
    /// rows measured earlier, far up the list: after the top and then the bottom were in view, the rows between count as
    /// nothing. Each layout measures the margin above and below the view where it lays it out, so until the next one a
    /// page goes no farther than what is left of that margin on its side, after the pages and the wheel turned since.
    /// A jump leaves the margin behind, so after one the page waits for the next layout ([`Self::reached`]).
    fn turn_page(&self, direction: i8) {
        if self.shared.jumped.get() {
            self.shared
                .queued
                .set(self.shared.queued.get() + i32::from(direction));
            return;
        }
        let height = self.list.viewport_bounds().size.height;
        if height <= px(0.) {
            return;
        }
        let direction = f32::from(direction);
        let bottom = self.bottom();
        let top = self.top();
        let moved = (top - self.shared.laid.get()) * direction;
        let step = (height * PAGE).min(px(OVERDRAW) - moved).max(px(0.));
        let goal = (top + step * direction).max(px(0.));
        // A goal less than a pixel short of the bottom is the bottom, as GPUI's own checks for the end take it: a
        // trackpad leaves the view at any fraction of a pixel, and GPUI would hold it there, above the bottom, and not
        // follow new rows.
        if direction > 0. && goal >= bottom - px(1.) {
            self.go_to_end();
        } else {
            self.list.set_offset_from_scrollbar(point(px(0.), -goal));
        }
    }

    /// Takes the view to the bottom, where it follows new rows, and forgets the rows that came unseen.
    fn go_to_end(&self) {
        self.list.scroll_to_end();
        self.shared.unseen.set(0);
    }

    /// How far the top of the view is from the top of the rows when it is at the bottom. The list tells where its rows
    /// end, which is above the bottom by the room below them.
    fn bottom(&self) -> Pixels {
        self.list.max_offset_for_scrollbar().y + self.shared.pad.get()
    }

    /// How far the top of the view is from the top of the rows.
    fn top(&self) -> Pixels {
        if self.at_bottom() {
            self.bottom()
        } else {
            -self.list.scroll_px_offset_for_scrollbar().y
        }
    }

    /// Whether the view is at the bottom, where the list follows new rows.
    fn at_bottom(&self) -> bool {
        self.list.logical_scroll_top().item_ix >= self.list.item_count()
    }

    /// Whether the list's first item is the head: 1 if it is, 0 if not.
    fn head(&self) -> usize {
        usize::from(self.shared.head.get())
    }

    /// Puts the head before the first row or takes it away. A head that comes while the view is at the very top shows.
    fn show_head(&self, shown: bool) {
        if self.shared.head.replace(shown) == shown {
            return;
        }
        if shown {
            let at_top = self.list.logical_scroll_top() == ListOffset::default();
            self.list.splice(0..0, 1);
            if at_top {
                self.list.scroll_to(ListOffset::default());
            }
        } else {
            self.list.splice(0..1, 0);
        }
    }

    /// Notes which ends the view is at, after a frame's layout, and says which of them, the first and the last, it has
    /// just reached. Rows that all fit in the view are at the top as well as at the bottom, so a short list asks for
    /// older rows too.
    ///
    /// The layout measured a margin around the view, where the pages turned until the next one may go. Pages turned
    /// after a jump waited for it, and turn now; it says whether they did, as the frame then drew the view where it
    /// jumped to, and the view needs another.
    fn reached(&self) -> (bool, bool, bool) {
        self.shared.laid.set(self.top());
        let count = self.list.item_count();
        let top = self.list.logical_scroll_top().item_ix;
        let fits = count > 0
            && self.list.viewport_bounds().size.height > px(0.)
            && self.list.max_offset_for_scrollbar().y <= px(0.);
        let at_last = top >= count;
        let at_first = fits || !at_last && top < self.head() + NEAR_FIRST;
        if at_last {
            self.shared.unseen.set(0);
        }
        let ends = (
            !self.shared.at_first.replace(at_first) && at_first,
            !self.shared.at_last.replace(at_last) && at_last,
        );
        let queued = if self.shared.jumped.replace(false) {
            self.shared.queued.replace(0)
        } else {
            0
        };
        let direction = if queued < 0 { -1 } else { 1 };
        for _ in 0..queued.unsigned_abs() {
            self.turn_page(direction);
        }
        (ends.0, ends.1, queued != 0)
    }
}

/// One row of a [`MessageList`]: the key it goes by and what it shows. The key stays with the row however rows come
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
/// What a press on the key to the bottom runs after the view has gone there.
pub type Pressed = Box<dyn Fn(&mut Window, &mut App)>;

/// The key to the bottom: its words from the number of rows that came unseen, and what a press runs.
struct Jump {
    label: Box<dyn Fn(usize) -> SharedString>,
    pressed: Option<Hook>,
}

/// A long list of rows that starts at the bottom: a conversation, a log. Rows fewer than fill it sit at its bottom. Each
/// frame makes, lays out and draws only the rows in view, and lays out the rows of a margin around them it has not yet
/// measured, so a frame costs the same for a hundred rows as for a hundred thousand.
///
/// It follows new rows while it is at the bottom and stays put while the reader is above it; rows put before the first
/// one leave the rows in view where they were. Above the bottom, a key to it comes once rows have come at the end
/// unseen, or when the app says it holds newer rows than the list ([`Self::newer`]).
///
/// A head, if given, stands before the first row and scrolls with the rows, such as a mark that the conversation starts
/// there. Assistive technology reads the list with its name and each row as an item, "k of n": its place among the rows
/// the state holds, the head not counted. It is told only of the rows drawn, so the keys move the view for it: the app
/// binds them to [`MessageListState::scroll_page_up`], [`MessageListState::scroll_page_down`],
/// [`MessageListState::scroll_to_start`] and [`MessageListState::scroll_to_end`].
#[derive(IntoElement)]
pub struct MessageList {
    id: ElementId,
    state: MessageListState,
    render_row: RenderRow,
    name: Option<SharedString>,
    gap: Pixels,
    inset: (Pixels, Pixels),
    newer: bool,
    head: Option<RenderHead>,
    jump: Option<Jump>,
    reach_first: Option<Hook>,
    reach_last: Option<Hook>,
}

impl MessageList {
    /// A list of the rows `state` holds, each made by `render_row` from its place, the oldest first, with the key it goes
    /// by ([`MessageRow`]).
    pub fn new(
        id: impl Into<ElementId>,
        state: &MessageListState,
        render_row: impl FnMut(usize, &mut Window, &mut App) -> MessageRow + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            render_row: Box::new(render_row),
            name: None,
            gap: px(0.),
            inset: (px(0.), px(0.)),
            newer: false,
            head: None,
            jump: None,
            reach_first: None,
            reach_last: None,
        }
    }

    /// The name assistive technology reads for the list.
    #[must_use]
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The room between two rows.
    #[must_use]
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = gap;
        self
    }

    /// The room between the rows and the list's sides (`x`) and its top and bottom (`y`). It scrolls with the rows.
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

    /// The key to the bottom: `label` makes its words from the number of rows that came unseen, and `pressed`, if
    /// given, runs after the view has gone to the bottom.
    #[must_use]
    pub fn jump(
        mut self,
        label: impl Fn(usize) -> SharedString + 'static,
        pressed: Option<Pressed>,
    ) -> Self {
        self.jump = Some(Jump {
            label: Box::new(label),
            pressed: pressed.map(Rc::from),
        });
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
}

impl RenderOnce for MessageList {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            state,
            mut render_row,
            name,
            gap,
            inset,
            newer,
            head,
            jump,
            reach_first,
            reach_last,
        } = self;
        state.show_head(head.is_some());
        let count = state.item_count();
        let half = gap / 2.;
        let pad = (inset.1 - half).max(px(0.));
        state.shared.pad.set(pad * 2.);
        let rows = list(state.list.clone(), move |ix, window, cx| {
            if let Some(head) = &head
                && ix == 0
            {
                return div()
                    .id("head")
                    .py(half)
                    .child(head(window, cx))
                    .into_any_element();
            }
            let row = ix - usize::from(head.is_some());
            let MessageRow { key, element } = render_row(row, window, cx);
            div()
                .id(key)
                .role(Role::ListItem)
                .aria_position_in_set(row + 1)
                .aria_size_of_set(count)
                .py(half)
                .child(element)
                .into_any_element()
        })
        .size_full()
        .px(inset.0)
        .py(pad);
        // Where the view is, read after the list has laid out this frame's rows. The hooks go with this frame.
        let watched = state.clone();
        let ends = canvas(
            move |_, window, cx| {
                let (first, last, again) = watched.reached();
                if again {
                    window.defer(cx, |window, _| window.refresh());
                }
                let hooks = [(first, reach_first), (last, reach_last)];
                for hook in hooks
                    .into_iter()
                    .filter_map(|(reached, hook)| hook.filter(|_| reached))
                {
                    window.defer(cx, move |window, cx| hook(window, cx));
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_0();
        let unseen = state.unseen();
        let away = state.is_scrolled_up() && unseen > 0 || newer;
        let selector = id.clone();
        div()
            .id(id.clone())
            .debug_selector(move || selector.to_string())
            .role(Role::List)
            .when_some(name, gpui::StatefulInteractiveElement::aria_label)
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(rows)
            .child(ends)
            .when_some(jump.filter(|_| away), |list, Jump { label, pressed }| {
                let to_bottom = state.clone();
                let key = SharedString::from(format!("{id}-jump"));
                let selector = key.clone();
                list.child(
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
                                to_bottom.scroll_to_end();
                                if let Some(pressed) = &pressed {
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
        AppContext as _, Context, Entity, InputEvent as _, Modifiers, Render, ScrollDelta,
        ScrollEvent, TestAppContext, TouchPhase, VisualTestContext, point, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{ActiveTheme as _, Scheme, Theme, ThemeMode, Tone};

    const ROW: f32 = 40.;
    const WIDTH: f32 = 320.;
    const HEIGHT: f32 = 400.;

    /// A list whose rows are named by a key that moves with them, so a test can find a row after rows came before it.
    struct Probe {
        state: MessageListState,
        keys: Rc<RefCell<Vec<u64>>>,
        made: Rc<Cell<usize>>,
        /// How many times a row's kept state was made new.
        kept: Rc<Cell<usize>>,
        heard: Rc<RefCell<Vec<&'static str>>>,
        head: bool,
        /// Whether the list is made with its hooks at the ends.
        listening: bool,
        /// The room above and below the rows.
        inset: Pixels,
    }

    /// What a row keeps between frames under its key, as focus or a text field's state is kept.
    #[derive(IntoElement)]
    struct Kept(Rc<Cell<usize>>);

    impl RenderOnce for Kept {
        fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
            let made = self.0;
            window.use_keyed_state("kept", cx, move |_, _| made.set(made.get() + 1));
            div()
        }
    }

    impl Probe {
        fn new(keys: impl IntoIterator<Item = u64>) -> Self {
            let keys: Vec<u64> = keys.into_iter().collect();
            Self {
                state: MessageListState::new(keys.len()),
                keys: Rc::new(RefCell::new(keys)),
                made: Rc::new(Cell::new(0)),
                kept: Rc::new(Cell::new(0)),
                heard: Rc::new(RefCell::new(Vec::new())),
                head: false,
                listening: true,
                inset: px(0.),
            }
        }

        fn with_head(mut self) -> Self {
            self.head = true;
            self
        }

        fn with_inset(mut self, inset: f32) -> Self {
            self.inset = px(inset);
            self
        }

        fn prepend(&mut self, keys: impl IntoIterator<Item = u64>) {
            let keys: Vec<u64> = keys.into_iter().collect();
            let added = keys.len();
            self.keys.borrow_mut().splice(0..0, keys);
            self.state.apply(ListChange::Prepended(added));
        }

        fn append(&mut self, keys: impl IntoIterator<Item = u64>) {
            let keys: Vec<u64> = keys.into_iter().collect();
            let added = keys.len();
            self.keys.borrow_mut().extend(keys);
            self.state.apply(ListChange::Appended(added));
        }

        fn drop_first(&mut self, count: usize) {
            self.keys.borrow_mut().drain(..count);
            self.state.apply(ListChange::Removed { at: 0, count });
        }
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let hair = cx.theme().tone(Tone::Hair);
            let keys = Rc::clone(&self.keys);
            let made = Rc::clone(&self.made);
            let kept = Rc::clone(&self.kept);
            let (first, last) = (Rc::clone(&self.heard), Rc::clone(&self.heard));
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
            div().size_full().child(
                MessageList::new("messages", &self.state, move |ix, _, _| {
                    made.set(made.get() + 1);
                    let key = keys.borrow()[ix];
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
                            .child(Kept(Rc::clone(&kept))),
                    )
                })
                .name("Lines")
                .inset(px(0.), self.inset)
                .head(head)
                .jump(
                    |unseen| {
                        if unseen == 0 {
                            "Newest".into()
                        } else {
                            format!("{unseen} new").into()
                        }
                    },
                    None,
                )
                .when(listening, |list| {
                    list.on_reach_first(move |_, _| first.borrow_mut().push("first"))
                        .on_reach_last(move |_, _| last.borrow_mut().push("last"))
                }),
            )
        }
    }

    fn open(
        cx: &mut TestAppContext,
        probe: impl FnOnce() -> Probe,
    ) -> (Entity<Probe>, VisualTestContext) {
        open_at(cx, HEIGHT, probe)
    }

    /// Opens the list in a view `height` tall.
    fn open_at(
        cx: &mut TestAppContext,
        height: f32,
        probe: impl FnOnce() -> Probe,
    ) -> (Entity<Probe>, VisualTestContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, _| probe());
        let window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(WIDTH), px(height)));
        window.run_until_parked();
        (probe, window)
    }

    fn page(probe: &Entity<Probe>, window: &mut VisualTestContext, up: bool) {
        probe.update(window, |probe, _| {
            if up {
                probe.state.scroll_page_up();
            } else {
                probe.state.scroll_page_down();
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

    fn scrolled_up(probe: &Entity<Probe>, window: &mut VisualTestContext) -> bool {
        read(probe, window, |probe| probe.state.is_scrolled_up())
    }

    fn rows(probe: &Entity<Probe>, window: &mut VisualTestContext) -> usize {
        read(probe, window, |probe| probe.state.item_count())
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
            let (probe, mut window) = open(cx, || Probe::new(0..rows));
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
    fn it_follows_new_rows_at_the_bottom_and_stays_put_above_it(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(0..1_000));
        assert!(!scrolled_up(&probe, &mut window));
        probe.update(&mut window, |probe, _| probe.append([1_000]));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(HEIGHT - ROW)));
        assert_eq!(read(&probe, &mut window, |probe| probe.state.unseen()), 0);

        // The reader turns the wheel up: the view stays where they left it while rows come.
        wheel(&mut window, 200.);
        let where_read = top_of(&mut window, line(990)).expect("a row being read");
        probe.update(&mut window, |probe, _| probe.append([1_001, 1_002, 1_003]));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(990)), Some(where_read));
        assert_eq!(top_of(&mut window, line(1_003)), None);
        assert_eq!(read(&probe, &mut window, |probe| probe.state.unseen()), 3);
        assert!(window.debug_bounds("messages-jump").is_some());

        // Back at the bottom it follows again, and the key goes.
        wheel(&mut window, -10_000.);
        assert_eq!(read(&probe, &mut window, |probe| probe.state.unseen()), 0);
        assert_eq!(top_of(&mut window, line(1_003)), Some(px(HEIGHT - ROW)));
        assert!(window.debug_bounds("messages-jump").is_none());
    }

    #[gpui::test]
    fn older_rows_leave_the_rows_in_view_where_they_were(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(1_000..2_000));
        wheel(&mut window, 300.);
        let where_read = top_of(&mut window, line(1_985)).expect("a row being read");
        probe.update(&mut window, |probe, _| probe.prepend(950..1_000));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(1_985)), Some(where_read));
        assert_eq!(rows(&probe, &mut window), 1_050);

        // At the bottom, older rows leave the bottom in view.
        wheel(&mut window, -10_000.);
        probe.update(&mut window, |probe, _| probe.prepend(900..950));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(1_999)), Some(px(HEIGHT - ROW)));
    }

    #[gpui::test]
    fn the_ends_are_heard_once_each_time_the_view_reaches_them(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(0..30));
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        // Opening at the bottom is not reaching it.
        assert!(heard.borrow().is_empty());
        wheel(&mut window, 200.);
        assert!(heard.borrow().is_empty());
        to_top(&mut window);
        wheel(&mut window, -10_000.);
        assert_eq!(*heard.borrow(), ["first", "last"]);

        // The state's own moves, as the keys make them, reach the ends as the wheel does.
        probe.update(&mut window, |probe, _| probe.state.scroll_to_start());
        draw(&mut window);
        probe.update(&mut window, |probe, _| probe.state.scroll_to_end());
        draw(&mut window);
        assert_eq!(*heard.borrow(), ["first", "last", "first", "last"]);
    }

    #[gpui::test]
    fn a_row_keeps_what_it_holds_when_rows_come_before_it_or_go(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(1_000..2_000));
        wheel(&mut window, 300.);
        draw(&mut window);
        let kept = read(&probe, &mut window, |probe| Rc::clone(&probe.kept));
        let where_read = top_of(&mut window, line(1_985)).expect("a row being read");

        // Fifty older rows come before the first, and then the fifty oldest go: the rows in view are the same rows.
        let before = kept.get();
        probe.update(&mut window, |probe, _| probe.prepend(950..1_000));
        draw(&mut window);
        probe.update(&mut window, |probe, _| probe.drop_first(50));
        draw(&mut window);
        assert_eq!(
            kept.get() - before,
            0,
            "rows in view made their state again"
        );
        assert_eq!(top_of(&mut window, line(1_985)), Some(where_read));
    }

    #[gpui::test]
    fn pages_turn_a_view_at_a_time_and_the_ends_are_a_key_away(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(0..1_000));
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        let page = (HEIGHT * PAGE / ROW) as u64;
        // At the bottom the view starts at row 990. Each page up moves nine rows, the tenth stays in sight.
        for turned in 1..=3 {
            probe.update(&mut window, |probe, _| probe.state.scroll_page_up());
            draw(&mut window);
            assert_eq!(top_of(&mut window, line(990 - turned * page)), Some(px(0.)));
        }
        assert!(scrolled_up(&probe, &mut window));
        for _ in 0..3 {
            probe.update(&mut window, |probe, _| probe.state.scroll_page_down());
            draw(&mut window);
        }
        assert!(!scrolled_up(&probe, &mut window));
        assert_eq!(top_of(&mut window, line(999)), Some(px(HEIGHT - ROW)));

        // The start and the end are one key away, and each is heard as reaching it.
        probe.update(&mut window, |probe, _| probe.state.scroll_to_start());
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(0)), Some(px(0.)));
        probe.update(&mut window, |probe, _| probe.state.scroll_to_end());
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(999)), Some(px(HEIGHT - ROW)));
        // Paging back down to the bottom reached it too.
        assert_eq!(*heard.borrow(), ["last", "first", "last"]);

        assert!(read(&probe, &mut window, |probe| probe
            .state
            .scroll_to_item(500)));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(500)), Some(px(0.)));
        assert!(!read(&probe, &mut window, |probe| probe
            .state
            .scroll_to_item(1_000)));
    }

    #[gpui::test]
    fn rows_that_all_fit_are_at_the_top_and_ask_for_older_ones(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(100..103));
        draw(&mut window);
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        assert_eq!(*heard.borrow(), ["first"]);
        assert!(!scrolled_up(&probe, &mut window));

        // Older rows come and still fit: it asks again. Once they fill the view and it is at the bottom, it waits.
        probe.update(&mut window, |probe, _| probe.prepend([98, 99]));
        draw(&mut window);
        assert_eq!(*heard.borrow(), ["first", "first"]);
        probe.update(&mut window, |probe, _| probe.prepend(40..98));
        draw(&mut window);
        draw(&mut window);
        assert_eq!(*heard.borrow(), ["first", "first"]);
    }

    #[gpui::test]
    fn a_hook_left_out_of_a_later_frame_runs_no_more(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(0..30));
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        probe.update(&mut window, |probe, _| probe.listening = false);
        draw(&mut window);
        to_top(&mut window);
        wheel(&mut window, -10_000.);
        assert!(heard.borrow().is_empty(), "{:?}", heard.borrow());
    }

    #[gpui::test]
    fn a_short_page_at_the_top_asks_again_and_a_full_one_does_not(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(100..130));
        let heard = read(&probe, &mut window, |probe| Rc::clone(&probe.heard));
        to_top(&mut window);
        assert_eq!(*heard.borrow(), ["first"]);

        // Two older rows come: the view is still at the top, so it asks for more.
        probe.update(&mut window, |probe, _| probe.prepend([98, 99]));
        draw(&mut window);
        assert_eq!(*heard.borrow(), ["first", "first"]);

        // A full page comes: the rows in view stay where they were, now far from the top, so it waits.
        let where_read = top_of(&mut window, line(100));
        probe.update(&mut window, |probe, _| probe.prepend(68..98));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(100)), where_read);
        assert_eq!(*heard.borrow(), ["first", "first"]);

        // The reader goes on up and reaches the top again: it asks again. An empty page comes, the last: nothing
        // changed, so it does not ask again, however many frames are drawn.
        draw(&mut window);
        to_top(&mut window);
        assert_eq!(*heard.borrow(), ["first", "first", "first"]);
        probe.update(&mut window, |probe, _| probe.prepend(std::iter::empty()));
        draw(&mut window);
        draw(&mut window);
        assert_eq!(*heard.borrow(), ["first", "first", "first"]);
    }

    #[gpui::test]
    fn the_list_lets_go_of_its_hooks_after_the_frame(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(0..30));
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
        let (probe, mut window) = open_at(cx, tall, || Probe::new(0..1_000));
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
        let (probe, mut window) = open_at(cx, tall, || Probe::new(0..1_000));
        // The top and then the bottom were in view: the rows near each end are measured, and the rows between, not
        // measured yet, count as nothing. At the bottom the view starts at row 940.
        probe.update(&mut window, |probe, _| probe.state.scroll_to_start());
        draw(&mut window);
        probe.update(&mut window, |probe, _| probe.state.scroll_to_end());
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
        assert!(read(&probe, &mut window, |probe| probe
            .state
            .scroll_to_item(500)));
        draw(&mut window);
        page(&probe, &mut window, true);
        assert_eq!(top_of(&mut window, line(500 - rows_a_page)), Some(px(0.)));
        page(&probe, &mut window, false);
        assert_eq!(top_of(&mut window, line(500)), Some(px(0.)));
    }

    #[gpui::test]
    fn pages_turned_before_a_frame_stay_in_the_rows_measured_above_it(cx: &mut TestAppContext) {
        let tall = 1_200.;
        let (probe, mut window) = open_at(cx, tall, || Probe::new(0..1_000));
        probe.update(&mut window, |probe, _| probe.state.scroll_to_start());
        draw(&mut window);
        probe.update(&mut window, |probe, _| probe.state.scroll_to_end());
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(970)), Some(px(0.)));

        // A key repeats faster than frames come: two pages of 27 rows before one frame would leave the 50 rows measured
        // above the view. The second turns what is left of them, 23 rows.
        probe.update(&mut window, |probe, _| {
            probe.state.scroll_page_up();
            probe.state.scroll_page_up();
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
        let (probe, mut window) = open_at(cx, tall, || Probe::new(0..1_000));
        probe.update(&mut window, |probe, _| probe.state.scroll_to_start());
        draw(&mut window);
        probe.update(&mut window, |probe, _| probe.state.scroll_to_end());
        draw(&mut window);

        probe.update(&mut window, |probe, _| {
            assert!(probe.state.scroll_to_item(500));
            probe.state.scroll_page_up();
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
        let (probe, mut window) = open_at(cx, tall, || Probe::new(0..1_000));
        probe.update(&mut window, |probe, _| probe.state.scroll_to_start());
        draw(&mut window);
        probe.update(&mut window, |probe, _| probe.state.scroll_to_end());
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(970)), Some(px(0.)));

        // 1,500px of wheel and then a page, before one frame: the page turns the 500px left of the 2,000px measured.
        let wheeled = ScrollEvent {
            position: point(px(WIDTH / 2.), px(tall / 2.)),
            ..wheel_event(1_500.)
        };
        window.update(|window, cx| {
            window.dispatch_event(wheeled.to_platform_input(), cx);
            probe.update(cx, |probe, _| probe.state.scroll_page_up());
        });
        draw(&mut window);
        let measured = (OVERDRAW / ROW) as u64;
        assert_eq!(top_of(&mut window, line(970 - measured)), Some(px(0.)));
    }

    #[gpui::test]
    fn a_page_down_a_fraction_short_of_the_bottom_reaches_it(cx: &mut TestAppContext) {
        // A trackpad leaves the view at any fraction of a pixel: here 360.75px above the bottom. A page is 360px, so
        // one down ends three quarters of a pixel short of it.
        let (probe, mut window) = open(cx, || Probe::new(0..1_000));
        wheel(&mut window, 360.75);
        assert!(scrolled_up(&probe, &mut window));

        // That is the bottom: the view goes there and follows a new row.
        page(&probe, &mut window, false);
        assert!(!scrolled_up(&probe, &mut window));
        probe.update(&mut window, |probe, _| probe.append([1_000]));
        draw(&mut window);
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(HEIGHT - ROW)));
    }

    #[gpui::test]
    fn a_page_up_and_one_down_from_the_bottom_of_an_inset_list_come_back_to_it(
        cx: &mut TestAppContext,
    ) {
        let inset = 20.;
        let (probe, mut window) = open(cx, || Probe::new(0..1_000).with_inset(inset));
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

        // One page down is back at the bottom, following new rows.
        page(&probe, &mut window, false);
        assert!(!scrolled_up(&probe, &mut window));
        assert_eq!(
            top_of(&mut window, line(999)),
            Some(px(HEIGHT - inset - ROW))
        );
        probe.update(&mut window, |probe, _| probe.append([1_000]));
        draw(&mut window);
        assert_eq!(
            top_of(&mut window, line(1_000)),
            Some(px(HEIGHT - inset - ROW))
        );
    }

    #[gpui::test]
    fn the_head_stands_before_the_first_row_and_is_not_counted(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(1_000..1_030));
        to_top(&mut window);
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(0.)));

        // The head comes while the view is at the very top: it shows, and the rows move down for it.
        probe.update(&mut window, |probe, _| probe.head = true);
        draw(&mut window);
        assert_eq!(top_of(&mut window, "start".to_owned()), Some(px(0.)));
        assert_eq!(top_of(&mut window, line(1_000)), Some(px(ROW)));
        assert_eq!(rows(&probe, &mut window), 30);

        // Older rows go after the head, which stays first.
        probe.update(&mut window, |probe, _| probe.prepend([999]));
        to_top(&mut window);
        assert_eq!(top_of(&mut window, "start".to_owned()), Some(px(0.)));
        assert_eq!(top_of(&mut window, line(999)), Some(px(ROW)));

        // Taken away, the rows are as before.
        probe.update(&mut window, |probe, _| probe.head = false);
        to_top(&mut window);
        assert_eq!(top_of(&mut window, "start".to_owned()), None);
        assert_eq!(rows(&probe, &mut window), 31);
    }

    #[gpui::test]
    fn a_reset_goes_to_the_bottom_and_forgets_what_came_unseen(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx, || Probe::new(0..1_000));
        wheel(&mut window, 400.);
        probe.update(&mut window, |probe, _| probe.append([1_000, 1_001]));
        draw(&mut window);
        assert_eq!(read(&probe, &mut window, |probe| probe.state.unseen()), 2);
        probe.update(&mut window, |probe, _| {
            *probe.keys.borrow_mut() = (5_000..5_040).collect();
            probe.state.apply(ListChange::Reset(40));
        });
        draw(&mut window);
        assert_eq!(read(&probe, &mut window, |probe| probe.state.unseen()), 0);
        assert_eq!(top_of(&mut window, line(5_039)), Some(px(HEIGHT - ROW)));
    }

    /// Each state by its name: few rows sitting at the bottom, a long list at its bottom, a long list read above its
    /// bottom while rows came, and a long list read at its top under its head.
    fn states() -> [(&'static str, Probe); 4] {
        [
            ("few", Probe::new(0..3)),
            ("bottom", Probe::new(0..200)),
            ("away", Probe::new(0..200)),
            ("start", Probe::new(0..200).with_head()),
        ]
    }

    /// What happens to each state after it opens: how far the wheel turns, and the rows that come at the end. The view
    /// at the start is taken to the top at once, as the scrollbar or a key does.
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
        for (name, probe) in states() {
            let mut probe = Some(probe);
            let (view, mut window) = open(cx, || probe.take().expect("one probe"));
            window.simulate_accessibility_activation();
            let (dy, rows) = moves(name);
            if dy != 0. {
                wheel(&mut window, dy);
            }
            view.update(&mut window, |probe, _| {
                probe.append(rows.iter().copied());
                if name == "start" {
                    probe.state.list.scroll_to(ListOffset::default());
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
        for (name, probe) in states() {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            let made: Rc<RefCell<Option<Entity<Probe>>>> = Rc::new(RefCell::new(None));
            let kept = Rc::clone(&made);
            let mut probe = Some(probe);
            let drawn = scene.draw_after(
                size(px(WIDTH), px(HEIGHT)),
                move |_, cx| {
                    let view = cx.new(|_| probe.take().expect("one probe"));
                    *kept.borrow_mut() = Some(view.clone());
                    view
                },
                |window, cx| {
                    let (dy, rows) = moves(name);
                    if dy != 0. {
                        window.dispatch_event(wheel_event(dy).to_platform_input(), cx);
                    }
                    if let Some(view) = made.borrow().as_ref() {
                        view.update(cx, |probe, _| {
                            probe.append(rows.iter().copied());
                            if name == "start" {
                                probe.state.list.scroll_to(ListOffset::default());
                            }
                        });
                    }
                },
            );
            insta::assert_snapshot!(format!("scene_{name}"), drawn);
        }
    }
}
