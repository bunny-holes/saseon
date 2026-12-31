//! A field that shows one of a list of items, and opens the list to choose another.

use gpui::{
    AnyElement, App, Context, DismissEvent, ElementId, Entity, EventEmitter, FocusHandle,
    Focusable, Hsla, IntoElement, Length, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, svg,
};
use gpui_base::IndexPath;

use crate::icon::IconName;
use crate::searchable_list::{
    Chooser, Field, Picker, SearchableListChange, SearchableListDelegate, SearchableListItem, field,
};
use crate::theme::ActiveTheme as _;
use crate::theme::unit;
use crate::{Disableable, Sizable, component::Size};

pub use crate::searchable_list::SearchableGroup as SelectGroup;
pub use crate::searchable_list::SearchableListDelegate as SelectDelegate;
pub use crate::searchable_list::SearchableListItem as SelectItem;
pub use crate::searchable_list::SearchableVec;

/// GPUI Kit's `Caret`: the chevron at the end of a select's field, sized for it, muted unless told.
#[derive(IntoElement)]
pub struct Caret {
    size: Size,
    color: Option<Hsla>,
}

impl Caret {
    /// The chevron of a field drawn at `size`.
    pub fn new(size: Size) -> Self {
        Self { size, color: None }
    }

    /// Its colour.
    #[must_use]
    pub fn text_color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for Caret {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let side = if matches!(self.size, Size::XSmall) {
            12.
        } else {
            16.
        };
        svg()
            .flex_none()
            .path(IconName::ChevronDown.path())
            .size(unit(side))
            .text_color(self.color.unwrap_or_else(|| cx.theme().muted()))
    }
}

type Value<D> = <<D as SearchableListDelegate>::Item as SearchableListItem>::Value;

/// What a [`SelectState`] tells the app.
pub enum SelectEvent<D: SearchableListDelegate> {
    /// An item was chosen, by the pointer or Return, or the choice was cleared: the value it stands for.
    Confirm(Option<Value<D>>),
}

/// GPUI Kit's `SelectState`: the items of a [`Select`], from a delegate (a `Vec`, or a [`SearchableVec`] to search),
/// which one is chosen, and whether the list is open. The app makes it once and draws `Select::new(&state)` in each
/// frame. It tells the app what is chosen with [`SelectEvent::Confirm`] and that the list closed with [`DismissEvent`].
///
/// [`SearchableVec`]: crate::searchable_list::SearchableVec
pub struct SelectState<D: SearchableListDelegate> {
    pub(crate) picker: Picker<D>,
    selected: Option<D::Item>,
}

impl<D: SearchableListDelegate> SelectState<D> {
    /// The items of `delegate`, the one at `selected_index` chosen.
    pub fn new(
        delegate: D,
        selected_index: Option<IndexPath>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let selected = selected_index.and_then(|ix| delegate.item(ix).cloned());
        Self {
            picker: Picker::new(delegate, cx),
            selected,
        }
    }

    /// Whether the list has a search at its top, which narrows it as one types.
    #[must_use]
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.picker.searchable = searchable;
        self
    }

    /// Choose the item at `ix`, or none, without telling the app.
    pub fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected = ix.and_then(|ix| self.picker.delegate.item(ix).cloned());
        self.selection_changed(cx);
    }

    /// Choose the item that stands for `value`, without telling the app.
    pub fn set_selected_value(&mut self, value: &Value<D>, _: &mut Window, cx: &mut Context<Self>) {
        self.selected = self
            .picker
            .delegate
            .position(value)
            .and_then(|ix| self.picker.delegate.item(ix).cloned());
        self.selection_changed(cx);
    }

    /// Take new items. The chosen one stays chosen if they have it.
    pub fn set_items(&mut self, items: D, _: &mut Window, cx: &mut Context<Self>) {
        self.picker.delegate = items;
        if let Some(value) = self.selected.as_ref().map(|item| item.value().clone()) {
            self.selected = self
                .picker
                .delegate
                .position(&value)
                .and_then(|ix| self.picker.delegate.item(ix).cloned());
        }
        self.picker.highlighted = None;
        self.selection_changed(cx);
    }

    fn selection_changed(&mut self, cx: &mut Context<Self>) {
        if self.picker.open {
            let row = self
                .selected_index(cx)
                .and_then(|ix| self.picker.row_at(ix, cx));
            self.picker.reveal_selection(row, cx);
        }
        cx.notify();
    }

    /// Where the chosen item is among the items listed now.
    pub fn selected_index(&self, _: &App) -> Option<IndexPath> {
        let value = self.selected.as_ref()?.value();
        self.picker.delegate.position(value)
    }

    /// The value of the chosen item.
    pub fn selected_value(&self) -> Option<&Value<D>> {
        self.selected.as_ref().map(SearchableListItem::value)
    }

    /// Move the focus to the field.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.picker.focus.focus(window, cx);
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if open == self.picker.open {
            return;
        }
        if open {
            let row = self
                .selected_index(cx)
                .and_then(|ix| self.picker.row_at(ix, cx));
            let search = self.picker.opened(row, window, cx);
            cx.spawn(async move |this, cx| {
                search.await;
                _ = this.update(cx, |_, cx| cx.notify());
            })
            .detach();
        } else {
            self.picker.open = false;
            cx.emit(DismissEvent);
        }
        cx.notify();
    }

    fn choose(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ix) = self
            .picker
            .path(row, cx)
            .filter(|_| self.picker.reachable(row, cx))
        else {
            return;
        };
        // One item is chosen: the one before is let go. The delegate may change or refuse that, as in GPUI Kit.
        let mut selection = Chooser::selection(self, cx);
        let mut changes: Vec<SearchableListChange> = selection
            .iter()
            .map(|(index, _)| SearchableListChange::Deselect { index: *index })
            .collect();
        changes.push(SearchableListChange::Select { index: ix });
        self.picker
            .delegate
            .on_will_change(&mut selection, &changes);
        self.picker.delegate.on_confirm(&selection);
        self.selected = selection.pop().map(|(_, item)| item);
        let value = self.selected.as_ref().map(|item| item.value().clone());
        cx.emit(SelectEvent::Confirm(value));
        self.set_open(false, window, cx);
        // After the behaviour layer's Return, which puts the focus in the list it has just been told is closed.
        let focus = self.picker.focus.clone();
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        cx.emit(SelectEvent::Confirm(None));
        cx.notify();
    }
}

impl<D: SearchableListDelegate> EventEmitter<SelectEvent<D>> for SelectState<D> {}
impl<D: SearchableListDelegate> EventEmitter<DismissEvent> for SelectState<D> {}

impl<D: SearchableListDelegate> Focusable for SelectState<D> {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.picker.focus.clone()
    }
}

/// GPUI Kit's `Select` in saseon's lines, on the behaviour layer's: a field as an [`crate::input::Input`] is drawn,
/// with the chosen item's words (or the placeholder, muted) and a chevron, that opens the list of items under it in a
/// floating box, the chosen one checked. The pointer, Return, Space and the arrows open it; the arrows go along the
/// items that can be chosen, Return or a press chooses one, Escape or a press outside closes it. It is read as a combo
/// box with its value, the list as a listbox and the row the arrows are on as focused.
///
/// ```ignore
/// let fruit = cx.new(|cx| SelectState::new(vec!["Apple", "Pear"], Some(IndexPath::new(0)), window, cx));
/// // In `render`:
/// Select::new(&fruit).placeholder("A fruit")
/// ```
#[derive(IntoElement)]
pub struct Select<D: SearchableListDelegate> {
    state: Entity<SelectState<D>>,
    field: Field,
}

impl<D: SearchableListDelegate> Select<D> {
    /// The field of `state`.
    pub fn new(state: &Entity<SelectState<D>>) -> Self {
        Self {
            state: state.clone(),
            field: Field::default(),
        }
    }

    /// A stable id, rather than the state's.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.field.id = Some(id.into());
        self
    }

    /// The words it shows, muted, while nothing is chosen; its name too, unless [`Self::accessibility_label`] says.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.field.placeholder = Some(placeholder.into());
        self
    }

    /// Its name for assistive technology.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.field.name = Some(name.into());
        self
    }

    /// An icon before the words.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.field.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// Whether a button at its end clears the choice while there is one.
    #[must_use]
    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.field.cleanable = cleanable;
        self
    }

    /// The width the list takes at least, the field's unless told.
    #[must_use]
    pub fn menu_width(mut self, width: impl Into<Length>) -> Self {
        self.field.menu_width = Some(width.into());
        self
    }

    /// Let long titles wrap to the menu width and fit each row to its content.
    #[must_use]
    pub fn variable_item_height(mut self, variable: bool) -> Self {
        self.field.variable_item_height = variable;
        self
    }

    /// How tall the list grows before it scrolls.
    #[must_use]
    pub fn menu_max_h(mut self, max_h: impl Into<Length>) -> Self {
        self.field.menu_max_h = Some(max_h.into());
        self
    }

    /// Words before the chosen item's, as "Sort: Newest".
    #[must_use]
    pub fn title_prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.field.title_prefix = Some(prefix.into());
        self
    }

    /// Whether a row shows where it matched the search, in bold.
    #[must_use]
    pub fn highlight_matches(mut self, highlight: bool) -> Self {
        self.field.highlight_matches = highlight;
        self
    }

    /// Whether the list bounces at its ends. saseon's lists stop at their ends: kept for GPUI Kit's call.
    #[must_use]
    pub fn scroll_bounce(self, _: bool) -> Self {
        self
    }

    /// Whether the field is drawn: its panel and its line. Off where something round it draws them.
    #[must_use]
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.field.appearance = appearance;
        self
    }

    /// What the list shows when a search keeps nothing: "Nothing found" unless told.
    #[must_use]
    pub fn empty<E: IntoElement>(
        mut self,
        empty: impl Fn(&mut Window, &App) -> E + 'static,
    ) -> Self {
        self.field.empty = Some(Box::new(move |window, cx| {
            empty(window, cx).into_any_element()
        }));
        self
    }

    /// The muted words in the search: "Search" unless told.
    #[must_use]
    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.field.search_placeholder = Some(placeholder.into());
        self
    }
}

impl<D: SearchableListDelegate> Disableable for Select<D> {
    fn disabled(mut self, disabled: bool) -> Self {
        self.field.disabled = disabled;
        self
    }
}

impl<D: SearchableListDelegate> Sizable for Select<D> {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.field.size = size.into();
        self
    }
}

impl<D: SearchableListDelegate> gpui_base::FocusableExt for Select<D> {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.field.focus_ring = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.field.focus_ring
    }
}

impl<D: SearchableListDelegate> Styled for Select<D> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.field.style
    }
}

impl<D: SearchableListDelegate> RenderOnce for Select<D> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        field(&self.state, self.field, window, cx)
    }
}

impl<D: SearchableListDelegate> Chooser for SelectState<D> {
    type D = D;
    const NAME: &'static str = "select";

    fn picker(&self) -> &Picker<D> {
        &self.picker
    }

    fn picker_mut(&mut self) -> &mut Picker<D> {
        &mut self.picker
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        Self::set_open(self, open, window, cx);
    }

    fn choose(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        Self::choose(self, row, window, cx);
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        Self::clear(self, cx);
    }

    fn shown(&self) -> Option<SharedString> {
        self.selected.as_ref().map(SearchableListItem::title)
    }

    fn display(&self) -> Option<AnyElement> {
        self.selected
            .as_ref()
            .and_then(SearchableListItem::display_title)
    }

    fn selection(&self, _: &App) -> Vec<(IndexPath, D::Item)> {
        self.selected
            .iter()
            .map(|item| {
                let ix = self
                    .picker
                    .delegate
                    .position(item.value())
                    .unwrap_or_default();
                (ix, item.clone())
            })
            .collect()
    }
}

#[cfg(test)]
mod viewport;

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Modifiers, ParentElement as _, Render, TestAppContext, VisualTestContext,
        div, px,
    };

    use super::*;
    use crate::searchable_list::SearchableVec;
    use crate::test::TestWindowExt as _;

    const FRUIT: [&str; 4] = ["Apple", "Banana", "Cherry", "Grape"];

    struct Probe {
        fruit: Entity<SelectState<SearchableVec<&'static str>>>,
        empty: Entity<SelectState<Vec<&'static str>>>,
        chosen: Vec<Option<&'static str>>,
    }

    impl Probe {
        fn new(open: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
            let fruit = cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(FRUIT.to_vec()),
                    Some(IndexPath::new(1)),
                    window,
                    cx,
                )
                .searchable(true)
            });
            let empty = cx.new(|cx| SelectState::new(FRUIT.to_vec(), None, window, cx));
            cx.subscribe(&fruit, |probe: &mut Self, _, event: &SelectEvent<_>, _| {
                let SelectEvent::Confirm(value) = event;
                probe.chosen.push(*value);
            })
            .detach();
            if open {
                fruit.update(cx, |state, cx| state.set_open(true, window, cx));
            }
            Self {
                fruit,
                empty,
                chosen: Vec::new(),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .size_full()
                .flex()
                .flex_col()
                .gap(px(8.))
                .w(px(240.))
                .bg(cx.theme().ground())
                .child(
                    Select::new(&self.fruit)
                        .id("fruit")
                        .placeholder("A fruit")
                        .cleanable(true),
                )
                .child(
                    Select::new(&self.empty)
                        .id("empty")
                        .placeholder("A fruit")
                        .with_size(Size::Small),
                )
        }
    }

    crate::test::states!(
        |window, cx| Probe::new(true, window, cx),
        (260., 320.),
        ["fruit", "empty", "listbox"]
    );

    fn opened(cx: &mut TestAppContext) -> (Entity<Probe>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        crate::test::open(cx, |window, cx| Probe::new(false, window, cx))
    }

    #[gpui::test]
    fn the_keys_open_it_go_along_and_choose(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert!(window.debug_bounds("listbox").is_some(), "Down opens it");
        let highlighted = |window: &mut VisualTestContext| {
            probe.read_with(window, |probe, cx| probe.fruit.read(cx).picker.highlighted)
        };
        assert_eq!(highlighted(&mut window), Some(1), "on the chosen one");
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert_eq!(highlighted(&mut window), Some(2));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(
            window.debug_bounds("listbox").is_none(),
            "Return chooses and closes it"
        );
        assert_eq!(
            probe.read_with(&window, |probe, _| probe.chosen.clone()),
            [Some("Cherry")]
        );
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(window.debug_bounds("listbox").is_some(), "Space opens it");
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(window.debug_bounds("listbox").is_none(), "Escape closes it");
        assert_eq!(probe.read_with(&window, |probe, _| probe.chosen.len()), 1);
    }

    #[gpui::test]
    fn typing_narrows_the_list_and_the_pointer_chooses(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let field = window.debug_bounds("fruit").expect("drawn").center();
        window.simulate_click(field, Modifiers::none());
        window.run_until_parked();
        window.simulate_input("ap");
        window.run_until_parked();
        let rows = probe.read_with(&window, |probe, cx| probe.fruit.read(cx).picker.rows(cx));
        assert_eq!(rows, 2, "Apple and Grape");
        let tree = crate::test::a11y_tree(&mut window);
        let grape = tree
            .lines()
            .any(|line| line.contains("ListBoxOption \"Grape\""));
        assert!(grape, "{tree}");
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(
            probe.read_with(&window, |probe, _| probe.chosen.clone()),
            [Some("Grape")]
        );
        // A press outside closes it.
        window.simulate_click(field, Modifiers::none());
        window.run_until_parked();
        assert!(window.debug_bounds("listbox").is_some());
        window.simulate_click(gpui::point(px(250.), px(300.)), Modifiers::none());
        window.run_until_parked();
        assert!(window.debug_bounds("listbox").is_none());
    }
}
