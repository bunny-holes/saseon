//! A field that shows what is chosen of a list of items, one or several, and opens the list to choose.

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

/// What a [`ComboboxState`] tells the app.
pub enum ComboboxEvent<D: SearchableListDelegate> {
    /// An item was chosen or let go, or the choice was cleared: the values of every item chosen now.
    Change(Vec<Value<D>>),
    /// The list closed: the values of every item chosen.
    Confirm(Vec<Value<D>>),
}

/// GPUI Kit's `ComboboxState`: the items of a [`Combobox`], from a delegate (a `Vec`, or a [`SearchableVec`] to
/// search), those chosen, and whether the list is open. With [`Self::multiple`] a press chooses or lets go of an item and
/// leaves the list open; without, it chooses the one item and closes it.
///
/// [`SearchableVec`]: crate::searchable_list::SearchableVec
pub struct ComboboxState<D: SearchableListDelegate> {
    picker: Picker<D>,
    selection: Vec<D::Item>,
    multiple: bool,
}

impl<D: SearchableListDelegate> ComboboxState<D> {
    /// The items of `delegate`, those at `selected_indices` chosen.
    pub fn new(
        delegate: D,
        selected_indices: Vec<IndexPath>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let selection = selected_indices
            .into_iter()
            .filter_map(|ix| delegate.item(ix).cloned())
            .collect();
        Self {
            picker: Picker::new(delegate, cx),
            selection,
            multiple: false,
        }
    }

    /// Whether several items can be chosen.
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Whether the list has a search at its top, which narrows it as one types.
    #[must_use]
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.picker.searchable = searchable;
        self
    }

    /// The values of the items chosen, in the order they were.
    pub fn selected_values(&self) -> Vec<Value<D>> {
        self.selection
            .iter()
            .map(|item| item.value().clone())
            .collect()
    }

    /// The value of the first item chosen.
    pub fn selected_value(&self) -> Option<Value<D>> {
        self.selection.first().map(|item| item.value().clone())
    }

    /// Choose the items that stand for `values`, without telling the app.
    pub fn set_selected_values(
        &mut self,
        values: &[Value<D>],
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.picker.delegate.perform_search("");
        self.selection = values
            .iter()
            .filter_map(|value| self.picker.row_of(value))
            .filter_map(|row| self.picker.item(row).cloned())
            .collect();
        cx.notify();
    }

    /// Choose the items at `indices`, without telling the app.
    pub fn set_selected_indices(
        &mut self,
        indices: impl IntoIterator<Item = IndexPath>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selection = indices
            .into_iter()
            .filter_map(|ix| self.picker.delegate.item(ix).cloned())
            .collect();
        cx.notify();
    }

    /// GPUI Kit's `add_selected_index`: choose the item at `index` as well (in its place, without [`Self::multiple`]),
    /// without telling the app. Whether it was chosen now: not when there is no item there or it was chosen already.
    pub fn add_selected_index(&mut self, index: IndexPath, cx: &mut Context<Self>) -> bool {
        let Some(item) = self.picker.delegate.item(index).cloned() else {
            return false;
        };
        if self
            .selection
            .iter()
            .any(|chosen| chosen.value() == item.value())
        {
            return false;
        }
        if !self.multiple {
            self.selection.clear();
        }
        self.selection.push(item);
        cx.notify();
        true
    }

    /// GPUI Kit's `remove_selected_index`: let go of the item at `index`, without telling the app. Whether it was
    /// chosen.
    pub fn remove_selected_index(&mut self, index: IndexPath, cx: &mut Context<Self>) -> bool {
        let Some(value) = self
            .picker
            .delegate
            .item(index)
            .map(|item| item.value().clone())
        else {
            return false;
        };
        let before = self.selection.len();
        self.selection.retain(|chosen| *chosen.value() != value);
        let removed = self.selection.len() != before;
        if removed {
            cx.notify();
        }
        removed
    }

    /// GPUI Kit's `query`: the words in the list's search, empty when it has none (it is made with the list of a
    /// [`Self::searchable`] state, the first time the list opens).
    pub fn query(&self, cx: &App) -> SharedString {
        self.picker
            .query
            .as_ref()
            .map_or_else(SharedString::default, |query| query.read(cx).value())
    }

    /// GPUI Kit's `set_query`: put `query` in the list's search, which narrows the list as typing would; nothing when
    /// the list has no search yet.
    pub fn set_query(&self, query: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
        if let Some(input) = &self.picker.query {
            let query = query.into();
            input.update(cx, |input, cx| input.set_value(query, window, cx));
        }
    }

    /// Let go of every item, and tell the app.
    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selection.clear();
        cx.emit(ComboboxEvent::Change(Vec::new()));
        cx.notify();
    }

    /// Take new items. Those chosen stay chosen if they have them.
    pub fn set_items(&mut self, items: D, _: &mut Window, cx: &mut Context<Self>) {
        self.picker.delegate = items;
        let values = self.selected_values();
        self.selection = values
            .iter()
            .filter_map(|value| self.picker.row_of(value))
            .filter_map(|row| self.picker.item(row).cloned())
            .collect();
        self.picker.highlighted = None;
        cx.notify();
    }

    /// Move the focus to the field.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.picker.focus.focus(window, cx);
    }

    fn is_chosen(&self, item: &D::Item) -> bool {
        self.selection
            .iter()
            .any(|chosen| chosen.value() == item.value())
    }
}

impl<D: SearchableListDelegate> EventEmitter<ComboboxEvent<D>> for ComboboxState<D> {}
impl<D: SearchableListDelegate> EventEmitter<DismissEvent> for ComboboxState<D> {}

impl<D: SearchableListDelegate> Focusable for ComboboxState<D> {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.picker.focus.clone()
    }
}

impl<D: SearchableListDelegate> Chooser for ComboboxState<D> {
    type D = D;
    const NAME: &'static str = "combobox";

    fn picker(&self) -> &Picker<D> {
        &self.picker
    }

    fn picker_mut(&mut self) -> &mut Picker<D> {
        &mut self.picker
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if open == self.picker.open {
            return;
        }
        if open {
            let row = self
                .selection
                .first()
                .and_then(|item| self.picker.row_of(item.value()));
            self.picker.opened(row, window, cx);
        } else {
            self.picker.open = false;
            cx.emit(ComboboxEvent::Confirm(self.selected_values()));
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
        if self.multiple {
            if self.is_chosen(&item) {
                self.selection
                    .retain(|chosen| chosen.value() != item.value());
            } else {
                self.selection.push(item);
            }
            self.picker.highlighted = Some(row);
            cx.emit(ComboboxEvent::Change(self.selected_values()));
            cx.notify();
            return;
        }
        self.selection = vec![item];
        cx.emit(ComboboxEvent::Change(self.selected_values()));
        self.set_open(false, window, cx);
        // After the behaviour layer's Return, which puts the focus in the list it has just been told is closed.
        let focus = self.picker.focus.clone();
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.clear_selection(cx);
    }

    fn shown(&self) -> Option<SharedString> {
        match self.selection.as_slice() {
            [] => None,
            [one] => Some(one.title()),
            many => Some(
                many.iter()
                    .map(|item| item.title().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
                    .into(),
            ),
        }
    }

    fn chosen_rows(&self) -> Vec<usize> {
        (0..self.picker.rows())
            .filter(|&row| {
                self.picker
                    .item(row)
                    .is_some_and(|item| self.is_chosen(item))
            })
            .collect()
    }
}

/// GPUI Kit's `Combobox` in saseon's lines, on the behaviour layer's: a field as a [`crate::select::Select`] is drawn,
/// with the words of the items chosen, joined, that opens the list of items under it, each chosen one checked. With
/// [`ComboboxState::multiple`] a press or Return chooses an item or lets it go and the list stays open until Escape or a
/// press outside. It is read as a combo box, the list as a listbox whose chosen options say so.
///
/// ```ignore
/// let tags = cx.new(|cx| ComboboxState::new(vec!["Work", "Home"], vec![], window, cx).multiple(true));
/// // In `render`:
/// Combobox::new(&tags).placeholder("Tags")
/// ```
#[derive(IntoElement)]
pub struct Combobox<D: SearchableListDelegate> {
    state: Entity<ComboboxState<D>>,
    field: Field,
}

impl<D: SearchableListDelegate> Combobox<D> {
    /// The field of `state`.
    pub fn new(state: &Entity<ComboboxState<D>>) -> Self {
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

impl<D: SearchableListDelegate> Disableable for Combobox<D> {
    fn disabled(mut self, disabled: bool) -> Self {
        self.field.disabled = disabled;
        self
    }
}

impl<D: SearchableListDelegate> Sizable for Combobox<D> {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.field.size = size.into();
        self
    }
}

impl<D: SearchableListDelegate> RenderOnce for Combobox<D> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        field(&self.state, self.field, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, ParentElement as _, Render, Styled as _, TestAppContext, div, px};

    use super::*;
    use crate::test::TestWindowExt as _;
    use crate::theme::ActiveTheme as _;

    struct Probe {
        tags: Entity<ComboboxState<Vec<&'static str>>>,
        changes: Vec<Vec<&'static str>>,
        confirmed: Vec<Vec<&'static str>>,
    }

    impl Probe {
        fn new(open: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
            let tags = cx.new(|cx| {
                ComboboxState::new(
                    vec!["Work", "Home", "Travel"],
                    vec![IndexPath::new(0), IndexPath::new(2)],
                    window,
                    cx,
                )
                .multiple(true)
            });
            cx.subscribe(
                &tags,
                |probe: &mut Self, _, event: &ComboboxEvent<_>, _| match event {
                    ComboboxEvent::Change(values) => probe.changes.push(values.clone()),
                    ComboboxEvent::Confirm(values) => probe.confirmed.push(values.clone()),
                },
            )
            .detach();
            if open {
                tags.update(cx, |state, cx| Chooser::set_open(state, true, window, cx));
            }
            Self {
                tags,
                changes: Vec::new(),
                confirmed: Vec::new(),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .w(px(240.))
                .size_full()
                .bg(cx.theme().ground())
                .child(Combobox::new(&self.tags).id("tags").placeholder("Tags"))
        }
    }

    crate::test::states!(
        |window, cx| Probe::new(true, window, cx),
        (260., 200.),
        ["tags", "listbox"]
    );

    #[gpui::test]
    fn several_are_chosen_and_the_list_stays_open(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, |window, cx| Probe::new(false, window, cx));
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(window.debug_bounds("listbox").is_some(), "still open");
        assert_eq!(
            probe.read_with(&window, |probe, _| probe.changes.clone()),
            [vec!["Work", "Travel", "Home"]]
        );
        window.update(|window, cx| window.press("up", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert_eq!(
            probe.read_with(&window, |probe, _| probe.confirmed.clone()),
            [vec!["Travel", "Home"]]
        );
        let tree = crate::test::a11y_tree(&mut window);
        assert!(tree.contains("value=\"Travel, Home\""), "{tree}");
    }

    #[gpui::test]
    fn kit_s_index_methods_choose_and_let_go_without_telling_the_app(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, |window, cx| Probe::new(false, window, cx));
        let tags = probe.read_with(&window, |probe, _| probe.tags.clone());
        window.update(|_, cx| {
            tags.update(cx, |tags, cx| {
                assert!(tags.add_selected_index(IndexPath::new(1), cx));
                assert!(
                    !tags.add_selected_index(IndexPath::new(1), cx),
                    "chosen already"
                );
                assert!(
                    !tags.add_selected_index(IndexPath::new(9), cx),
                    "no item there"
                );
                assert!(tags.remove_selected_index(IndexPath::new(0), cx));
                assert!(
                    !tags.remove_selected_index(IndexPath::new(0), cx),
                    "let go already"
                );
            });
            assert_eq!(tags.read(cx).selected_values(), vec!["Travel", "Home"]);
            assert_eq!(tags.read(cx).query(cx), "", "no search yet");
        });
        window.run_until_parked();
        assert!(probe.read_with(&window, |probe, _| probe.changes.is_empty()));
    }
}
