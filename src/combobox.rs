//! A field that shows what is chosen of a list of items, one or several, and opens the list to choose.

use gpui::{
    AnyElement, App, Context, DismissEvent, ElementId, Entity, EventEmitter, FocusHandle,
    Focusable, IntoElement, Length, RenderOnce, SharedString, StyleRefinement, Styled, Window,
};
use gpui_base::IndexPath;

use crate::searchable_list::{
    Chooser, Field, Picker, SearchableListChange, SearchableListDelegate, SearchableListItem, field,
};
use crate::{Disableable, Sizable, component::Size};

pub use crate::select::Caret;

type Value<D> = <<D as SearchableListDelegate>::Item as SearchableListItem>::Value;

/// GPUI Kit's `ComboboxChange`: a [`SearchableListChange`].
pub type ComboboxChange = SearchableListChange;

/// What a [`ComboboxState`] tells the app.
pub enum ComboboxEvent<D: SearchableListDelegate> {
    /// An item was chosen or let go, or the choice was cleared: the values of every item chosen now.
    Change(Vec<Value<D>>),
    /// The list closed: the values of every item chosen.
    Confirm(Vec<Value<D>>),
}

/// What [`Combobox::render_trigger`] draws from: what is chosen, the placeholder, whether the list is open.
pub struct ComboboxTriggerContext<'a, D: SearchableListDelegate> {
    selection: &'a [(IndexPath, D::Item)],
    placeholder: Option<&'a SharedString>,
    open: bool,
    disabled: bool,
    size: Size,
}

impl<'a, D: SearchableListDelegate> ComboboxTriggerContext<'a, D> {
    /// The items chosen, with where each is listed; empty when none is.
    pub fn selection(&self) -> &'a [(IndexPath, D::Item)] {
        self.selection
    }

    /// The words shown while nothing is chosen.
    pub fn placeholder(&self) -> Option<&'a SharedString> {
        self.placeholder
    }

    /// Whether the list is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether the field is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// The field's size.
    pub fn size(&self) -> Size {
        self.size
    }
}

/// GPUI Kit's `ComboboxState`: the items of a [`Combobox`], from a delegate (a `Vec`, or a [`SearchableVec`] to
/// search), those chosen, and whether the list is open. With [`Self::multiple`] a press chooses or lets go of an item and
/// leaves the list open; without, it chooses the one item and closes it. The delegate sees every change before it is
/// made ([`SearchableListDelegate::on_will_change`]) and the choice when the list closes
/// ([`SearchableListDelegate::on_confirm`]).
///
/// [`SearchableVec`]: crate::searchable_list::SearchableVec
pub struct ComboboxState<D: SearchableListDelegate> {
    picker: Picker<D>,
    selection: Vec<(IndexPath, D::Item)>,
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
            .filter_map(|ix| Some((ix, delegate.item(ix)?.clone())))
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
            .map(|(_, item)| item.value().clone())
            .collect()
    }

    /// The value of the first item chosen.
    pub fn selected_value(&self) -> Option<Value<D>> {
        self.selection.first().map(|(_, item)| item.value().clone())
    }

    /// The items chosen, with where each was listed when it was.
    pub fn selection(&self) -> &[(IndexPath, D::Item)] {
        &self.selection
    }

    /// Choose the items that stand for `values`, without telling the app. The search is emptied first, so every
    /// item can be found.
    pub fn set_selected_values(
        &mut self,
        values: &[Value<D>],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(query) = &self.picker.query {
            query.update(cx, |query, cx| query.set_value("", window, cx));
        }
        self.picker.query_text = SharedString::default();
        drop(self.picker.delegate.perform_search("", window, cx));
        let indices: Vec<IndexPath> = values
            .iter()
            .filter_map(|value| self.picker.delegate.position(value))
            .collect();
        self.set_selected_indices(indices, window, cx);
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
            .filter_map(|ix| Some((ix, self.picker.delegate.item(ix)?.clone())))
            .collect();
        cx.notify();
    }

    /// GPUI Kit's `add_selected_index`: choose the item at `index` as well (in its place, without [`Self::multiple`]),
    /// without telling the app. Whether it was chosen now: not when there is no item there or it was chosen already.
    pub fn add_selected_index(&mut self, index: IndexPath, cx: &mut Context<Self>) -> bool {
        let Some(item) = self.picker.delegate.item(index).cloned() else {
            return false;
        };
        if self.is_chosen(&item) {
            return false;
        }
        if !self.multiple {
            self.selection.clear();
        }
        self.selection.push((index, item));
        cx.notify();
        true
    }

    /// GPUI Kit's `remove_selected_index`: let go of the item at `index`, without telling the app. Whether it was
    /// chosen.
    pub fn remove_selected_index(&mut self, index: IndexPath, cx: &mut Context<Self>) -> bool {
        let value = self
            .picker
            .delegate
            .item(index)
            .map(|item| item.value().clone());
        let before = self.selection.len();
        self.selection.retain(|(ix, chosen)| match &value {
            Some(value) => chosen.value() != value,
            None => *ix != index,
        });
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
            .filter_map(|value| {
                let ix = self.picker.delegate.position(value)?;
                Some((ix, self.picker.delegate.item(ix)?.clone()))
            })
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
            .any(|(_, chosen)| chosen.value() == item.value())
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
                .and_then(|(_, item)| self.picker.row_of(item.value(), cx));
            let search = self.picker.opened(row, window, cx);
            cx.spawn(async move |this, cx| {
                search.await;
                _ = this.update(cx, |_, cx| cx.notify());
            })
            .detach();
        } else {
            self.picker.open = false;
            self.picker.delegate.on_confirm(&self.selection);
            cx.emit(ComboboxEvent::Confirm(self.selected_values()));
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
        let Some(item) = self.picker.delegate.item(ix).cloned() else {
            return;
        };
        // What GPUI Kit's strategy would do, which the delegate may change or refuse.
        let changes = if self.multiple {
            if self.is_chosen(&item) {
                vec![SearchableListChange::Deselect { index: ix }]
            } else {
                vec![SearchableListChange::Select { index: ix }]
            }
        } else {
            let mut changes: Vec<SearchableListChange> = self
                .selection
                .iter()
                .map(|(index, _)| SearchableListChange::Deselect { index: *index })
                .collect();
            changes.push(SearchableListChange::Select { index: ix });
            changes
        };
        let mut selection = std::mem::take(&mut self.selection);
        self.picker
            .delegate
            .on_will_change(&mut selection, &changes);
        self.selection = selection;
        cx.emit(ComboboxEvent::Change(self.selected_values()));
        if self.multiple {
            self.picker.highlighted = Some(row);
            cx.notify();
            return;
        }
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
            [(_, one)] => Some(one.title()),
            many => Some(
                many.iter()
                    .map(|(_, item)| item.title().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
                    .into(),
            ),
        }
    }

    fn display(&self) -> Option<AnyElement> {
        match self.selection.as_slice() {
            [(_, one)] => one.display_title(),
            _ => None,
        }
    }

    fn selection(&self, _: &App) -> Vec<(IndexPath, D::Item)> {
        self.selection.clone()
    }
}

type TriggerRenderer<D> =
    Box<dyn Fn(&ComboboxTriggerContext<D>, &mut Window, &mut App) -> AnyElement>;
type FooterRenderer = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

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
    render_trigger: Option<TriggerRenderer<D>>,
    footer: Option<FooterRenderer>,
}

impl<D: SearchableListDelegate> Combobox<D> {
    /// The field of `state`.
    pub fn new(state: &Entity<ComboboxState<D>>) -> Self {
        Self {
            state: state.clone(),
            field: Field::default(),
            render_trigger: None,
            footer: None,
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

    /// The icon that marks a chosen item, a check unless told.
    #[must_use]
    pub fn check_icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.field.check_icon = Some(crate::icon::glyph(icon));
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

    /// How tall the list grows before it scrolls.
    #[must_use]
    pub fn menu_max_h(mut self, max_h: impl Into<Length>) -> Self {
        self.field.menu_max_h = Some(max_h.into());
        self
    }

    /// Whether a row shows where it matched the search, in bold.
    #[must_use]
    pub fn highlight_matches(mut self, highlight: bool) -> Self {
        self.field.highlight_matches = highlight;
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

    /// Whether the field is drawn: its panel and its line. Off where something round it draws them.
    #[must_use]
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.field.appearance = appearance;
        self
    }

    /// Draw the field's content in place of the chosen items' words, from what is chosen.
    #[must_use]
    pub fn render_trigger<E: IntoElement>(
        mut self,
        f: impl Fn(&ComboboxTriggerContext<D>, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.render_trigger = Some(Box::new(move |trigger, window, cx| {
            f(trigger, window, cx).into_any_element()
        }));
        self
    }

    /// Something under the items, past a hair line, at the foot of the list.
    #[must_use]
    pub fn footer<E: IntoElement>(
        mut self,
        f: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.footer = Some(Box::new(move |window, cx| f(window, cx).into_any_element()));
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

impl<D: SearchableListDelegate> gpui_base::FocusableExt for Combobox<D> {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.field.focus_ring = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.field.focus_ring
    }
}

impl<D: SearchableListDelegate> Styled for Combobox<D> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.field.style
    }
}

impl<D: SearchableListDelegate> RenderOnce for Combobox<D> {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(render) = self.render_trigger {
            let (selection, open) = {
                let state = self.state.read(cx);
                (state.selection.clone(), state.picker.open)
            };
            let trigger = ComboboxTriggerContext::<D> {
                selection: &selection,
                placeholder: self.field.placeholder.as_ref(),
                open,
                disabled: self.field.disabled,
                size: self.field.size,
            };
            self.field.trigger = Some(render(&trigger, window, cx));
        }
        if self.state.read(cx).picker.open {
            self.field.footer = self.footer.map(|footer| footer(window, cx));
        }
        field(&self.state, self.field, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, ParentElement as _, Render, TestAppContext, div, px};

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
