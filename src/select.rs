//! A field that shows one of a list of items, and opens the list to choose another.

use gpui::{
    App, Context, DismissEvent, ElementId, Entity, EventEmitter, FocusHandle, Focusable,
    IntoElement, Pixels, RenderOnce, SharedString, Window,
};
use gpui_base::IndexPath;

use crate::icon::IconNamed;
use crate::searchable_list::{
    Chooser, Field, Picker, SearchableListDelegate, SearchableListItem, field,
};
use crate::{Disableable, Sizable, component::Size};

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
        cx.notify();
    }

    /// Choose the item that stands for `value`, without telling the app.
    pub fn set_selected_value(&mut self, value: &Value<D>, _: &mut Window, cx: &mut Context<Self>) {
        self.selected = self
            .picker
            .row_of(value)
            .and_then(|row| self.picker.item(row).cloned());
        cx.notify();
    }

    /// Take new items. The chosen one stays chosen if they have it.
    pub fn set_items(&mut self, items: D, _: &mut Window, cx: &mut Context<Self>) {
        self.picker.delegate = items;
        if let Some(value) = self.selected.as_ref().map(|item| item.value().clone()) {
            self.selected = self
                .picker
                .row_of(&value)
                .and_then(|row| self.picker.item(row).cloned());
        }
        self.picker.highlighted = None;
        cx.notify();
    }

    /// Where the chosen item is among the items listed now.
    pub fn selected_index(&self, _: &App) -> Option<IndexPath> {
        let value = self.selected.as_ref()?.value();
        self.picker.row_of(value).map(IndexPath::new)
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
            let row = self.selected_index(cx).map(|ix| ix.row);
            self.picker.opened(row, window, cx);
        } else {
            self.picker.open = false;
            cx.emit(DismissEvent);
        }
        cx.notify();
    }

    fn choose(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self
            .picker
            .item(row)
            .filter(|item| !item.disabled())
            .cloned()
        else {
            return;
        };
        let value = item.value().clone();
        self.selected = Some(item);
        cx.emit(SelectEvent::Confirm(Some(value)));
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
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.field.icon = Some(icon.path());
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
    pub fn menu_width(mut self, width: impl Into<Pixels>) -> Self {
        self.field.menu_width = Some(width.into());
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

    fn chosen_rows(&self) -> Vec<usize> {
        self.selected
            .as_ref()
            .and_then(|item| self.picker.row_of(item.value()))
            .into_iter()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Modifiers, ParentElement as _, Render, Styled as _, TestAppContext,
        VisualTestContext, div, px,
    };

    use super::*;
    use crate::searchable_list::SearchableVec;
    use crate::test::TestWindowExt as _;
    use crate::theme::ActiveTheme as _;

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
        let rows = probe.read_with(&window, |probe, cx| probe.fruit.read(cx).picker.rows());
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
