//! The state of a list of many rows, and the element that draws it.

mod selection;
mod variable;

use std::ops::Range;
use std::time::Duration;

use gpui::{
    App, AppContext as _, AvailableSpace, ClickEvent, Context, Entity, EventEmitter, FocusHandle,
    Focusable, InteractiveElement as _, IntoElement, KeyBinding, MouseButton, ParentElement as _,
    Pixels, Render, RenderOnce, Role, ScrollStrategy, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, Window, div,
    prelude::FluentBuilder as _, size,
};
use gpui_base::actions::{
    Cancel, Confirm, ExtendSelectionDown, ExtendSelectionUp, SelectDown, SelectUp,
};
use gpui_base::{
    ElementExt as _, Scrollbar, StyledExt as _, VirtualListScrollHandle, v_virtual_list,
};
use saseon_core::selection::{Pick, RowSelection};
use saseon_kit::list_rows::{MeasuredEntrySize, RowEntry, RowsCache};

use super::ListDelegate;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::input::{Input, InputEvent, InputState, SelectAll};
use crate::space::Space;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Tone, making};
use crate::{IndexPath, Selectable, Sizable, component::Size};

/// The key context of a list.
const CONTEXT: &str = "List";

/// Binds a list's keys: Up and Down move the selection, Return chooses the selected row (with the platform's command
/// key, as the secondary choice), Escape lets go. [`crate::init`] calls it.
pub(crate) fn init(cx: &mut App) {
    let secondary = if cx.platform_info().is_mac() {
        "cmd-enter"
    } else {
        "ctrl-enter"
    };
    cx.bind_keys([
        KeyBinding::new("escape", Cancel, Some(CONTEXT)),
        KeyBinding::new("enter", Confirm { secondary: false }, Some(CONTEXT)),
        KeyBinding::new(secondary, Confirm { secondary: true }, Some(CONTEXT)),
        KeyBinding::new("up", SelectUp, Some(CONTEXT)),
        KeyBinding::new("down", SelectDown, Some(CONTEXT)),
        KeyBinding::new("shift-up", ExtendSelectionUp, Some(CONTEXT)),
        KeyBinding::new("shift-down", ExtendSelectionDown, Some(CONTEXT)),
        KeyBinding::new(
            if cx.platform_info().is_mac() {
                "cmd-a"
            } else {
                "ctrl-a"
            },
            SelectAll,
            Some(CONTEXT),
        ),
    ]);
}

/// What a [`ListState`] tells those who subscribe to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListEvent {
    /// The selection moved to the row, by the keys.
    Select(IndexPath),
    /// The row was chosen: pressed, or Return pressed on it.
    Confirm(IndexPath),
    /// Escape was pressed on the list.
    Cancel,
}

/// The state of a [`List`], as GPUI Kit's `ListState`: the app's [`ListDelegate`], the selected row, the search and
/// where the list is scrolled. The list is one stop in the tab order (its search field, when it has one), and the keys
/// move the selection inside it.
pub struct ListState<D: ListDelegate> {
    focus_handle: FocusHandle,
    query: Entity<InputState>,
    delegate: D,
    rows: RowsCache,
    measurements: Option<Box<variable::Measurements>>,
    viewport: Option<gpui::Size<Pixels>>,
    selection: RowSelection,
    selected: Option<IndexPath>,
    scroll: VirtualListScrollHandle,
    deferred_scroll: Option<(IndexPath, ScrollStrategy)>,
    searchable: bool,
    selectable: bool,
    last_query: Option<String>,
    options: Options,
    searching: Task<()>,
    right_clicked: Option<IndexPath>,
    loading_more: Task<()>,
    _query_changes: Subscription,
}

/// What the [`List`] element hands its state each time it is drawn.
#[derive(Clone, Default)]
struct Options {
    size: Size,
    scrollbar_hidden: bool,
    expose_all_rows: bool,
    search_placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
}

impl<D: ListDelegate> ListState<D> {
    /// A list of the rows `delegate` gives, with nothing selected and no search field.
    pub fn new(delegate: D, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        let query_changes = cx.subscribe_in(&query, window, Self::on_query);
        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            query,
            delegate,
            rows: RowsCache::default(),
            measurements: None,
            viewport: None,
            selection: RowSelection::new(cx),
            selected: None,
            scroll: VirtualListScrollHandle::new(),
            deferred_scroll: None,
            searchable: false,
            selectable: true,
            last_query: None,
            options: Options::default(),
            searching: Task::ready(()),
            right_clicked: None,
            loading_more: Task::ready(()),
            _query_changes: query_changes,
        }
    }

    /// Put a search field over the rows, which asks [`ListDelegate::perform_search`] as it changes; none unless told.
    #[must_use]
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// Put the search field over the rows, or take it away.
    pub fn set_searchable(&mut self, searchable: bool, cx: &mut Context<Self>) {
        if self.searchable != searchable {
            self.searchable = searchable;
            cx.notify();
        }
    }

    /// Whether the keys and the pointer select a row; they do unless told.
    #[must_use]
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Let the keys and the pointer select a row, or not.
    pub fn set_selectable(&mut self, selectable: bool, cx: &mut Context<Self>) {
        self.selectable = selectable;
        cx.notify();
    }

    /// The app's rows.
    pub fn delegate(&self) -> &D {
        &self.delegate
    }

    /// The app's rows, to change; call `cx.notify()` after.
    pub fn delegate_mut(&mut self) -> &mut D {
        self.invalidate_item_heights();
        &mut self.delegate
    }

    /// Move the focus to the list, or to its search field when it has one.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus_handle(cx).focus(window, cx);
    }

    /// Select only `ix`, or none. This leaves scrolling and `ListEvent` subscribers alone.
    pub fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if ix.is_some_and(|ix| self.delegate.is_item_disabled(ix, cx)) {
            return;
        }
        if self.is_multiple() {
            self.set_selected_indices(ix, window, cx);
        } else {
            self.selected = ix;
            self.delegate.set_selected_index(ix, window, cx);
            cx.notify();
        }
    }

    /// The lead row, provided it is selected.
    pub fn selected_index(&self) -> Option<IndexPath> {
        self.selected
            .filter(|_| !self.is_multiple() || self.selection.lead_selected())
    }

    /// Write `query` in the search field and search for it.
    pub fn set_query(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.query.update(cx, |input, cx| {
            input.set_value(query.to_owned(), window, cx);
        });
        self.search(query.trim().to_owned(), window, cx);
    }

    /// Scroll so that the row at `ix` shows, by `strategy`, once the list is drawn next.
    pub fn scroll_to_item(
        &mut self,
        ix: IndexPath,
        strategy: ScrollStrategy,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.deferred_scroll = Some((ix, strategy));
        cx.notify();
    }

    /// Scroll so that the selected row shows.
    pub fn scroll_to_selected_item(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(ix) = self.selected {
            self.deferred_scroll = Some((ix, ScrollStrategy::Nearest));
            cx.notify();
        }
    }

    /// True while the list's search field is composing text.
    pub fn is_composing(&self, cx: &App) -> bool {
        self.searchable && self.query.read(cx).is_composing()
    }

    /// Move to the next enabled item, as with Down.
    pub fn select_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selectable && !self.is_composing(cx) {
            self.step(true, window, cx);
        }
    }

    /// Move to the previous enabled item, as with Up.
    pub fn select_previous(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selectable && !self.is_composing(cx) {
            self.step(false, window, cx);
        }
    }

    /// Confirm the current selection only if it still exists and the input method is idle.
    pub fn confirm_selection(
        &mut self,
        secondary: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.confirm(secondary, window, cx);
    }

    /// The handle the rows scroll by.
    pub fn scroll_handle(&self) -> &VirtualListScrollHandle {
        &self.scroll
    }

    /// Asks the delegate for the rows `query` keeps and selects none of them, for an input that offers the list
    /// under it ([`crate::input::Input::list`]).
    pub(crate) fn suggest(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.measurements = None;
        let search = self.delegate.perform_search(query, window, cx);
        if self.is_multiple() {
            self.filter_selection(window, cx);
        } else {
            self.set_selected_index(None, window, cx);
        }
        self.searching = cx.spawn_in(window, async move |this, window| {
            search.await;
            _ = this.update_in(window, |this, _, cx| {
                this.scroll.scroll_to_item(0, ScrollStrategy::Top);
                cx.notify();
            });
        });
        cx.notify();
    }

    /// Chooses the selected row, as Return does, and says whether there was one.
    pub(crate) fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.confirm(false, window, cx)
    }

    /// How tall the rows stand together, and whether the delegate is still looking for them.
    pub(crate) fn rows_height(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Pixels, bool) {
        self.prepare_rows(window, cx);
        (
            self.measurements
                .as_ref()
                .map_or_else(|| self.rows.height(), |m| m.height),
            self.delegate.loading(cx),
        )
    }

    fn on_query(
        &mut self,
        query: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(event, InputEvent::Change) {
            return;
        }
        let text = query.read(cx).value().trim().to_owned();
        if self.last_query.as_ref() != Some(&text) {
            self.search(text, window, cx);
        }
    }

    /// Search the delegate's rows, preserving multiple selection by key. In single selection
    /// the first enabled result is selected. Scroll to the top once the search finishes.
    fn search(&mut self, query: String, window: &mut Window, cx: &mut Context<Self>) {
        self.query
            .update(cx, |input, cx| input.set_loading(true, window, cx));
        self.measurements = None;
        let search = self.delegate.perform_search(&query, window, cx);
        if self.is_multiple() {
            self.filter_selection(window, cx);
        } else {
            let first = (0..self.delegate.sections_count(cx).max(1)).find_map(|section| {
                (0..self.delegate.items_count(section, cx))
                    .map(|row| IndexPath::new(row).section(section))
                    .find(|&ix| !self.delegate.is_item_disabled(ix, cx))
            });
            self.select(first, false, window, cx);
        }
        self.searching = cx.spawn_in(window, async move |this, window| {
            search.await;
            _ = this.update_in(window, |this, _, _| {
                this.scroll.scroll_to_item(0, ScrollStrategy::Top);
                this.last_query = Some(query);
            });
            // A search that ends at once would blink the field's spinner.
            window
                .background_executor()
                .timer(Duration::from_millis(100))
                .await;
            _ = this.update_in(window, |this, window, cx| {
                this.query
                    .update(cx, |input, cx| input.set_loading(false, window, cx));
            });
        });
    }

    /// The first row of the first section with rows, asked of the delegate rather than of the rows as last drawn.
    fn first_row(&self, cx: &App) -> Option<IndexPath> {
        (0..self.delegate.sections_count(cx).max(1))
            .find(|&section| self.delegate.items_count(section, cx) > 0)
            .map(|section| IndexPath::default().section(section))
    }

    /// Selects `ix` and scrolls to it, telling the subscribers when `tell`.
    fn select(
        &mut self,
        ix: Option<IndexPath>,
        tell: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.selectable {
            return;
        }
        self.set_selected_index(ix, window, cx);
        self.scroll_to_selected_item(window, cx);
        if let (true, Some(ix)) = (tell, ix) {
            cx.emit(ListEvent::Select(ix));
        }
        cx.notify();
    }

    fn on_select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        self.select_previous(window, cx);
    }

    fn on_select_down(&mut self, _: &SelectDown, window: &mut Window, cx: &mut Context<Self>) {
        self.select_next(window, cx);
    }

    fn on_confirm(&mut self, confirm: &Confirm, window: &mut Window, cx: &mut Context<Self>) {
        self.confirm_selection(confirm.secondary, window, cx);
    }

    fn confirm(&mut self, secondary: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(ix) = self.selected_index() else {
            return false;
        };
        // The delegate can already have new search results while the layout cache
        // still describes the previous frame.
        if !self.selectable
            || self.is_composing(cx)
            || ix.section >= self.delegate.sections_count(cx).max(1)
            || ix.row >= self.delegate.items_count(ix.section, cx)
            || self.delegate.is_item_disabled(ix, cx)
        {
            return false;
        }
        self.delegate.set_selected_index(Some(ix), window, cx);
        self.delegate.confirm(secondary, window, cx);
        cx.emit(ListEvent::Confirm(ix));
        cx.notify();
        true
    }

    fn on_cancel(&mut self, _: &Cancel, window: &mut Window, cx: &mut Context<Self>) {
        // A dialog or a popup around the list closes on Escape too.
        cx.propagate();
        self.set_selected_index(None, window, cx);
        self.delegate.cancel(window, cx);
        cx.emit(ListEvent::Cancel);
        cx.notify();
    }

    /// Keep the row a right press is on, or none, and tell the delegate.
    pub fn set_right_clicked_index(
        &mut self,
        ix: Option<IndexPath>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.right_clicked = ix;
        self.delegate.set_right_clicked_index(ix, window, cx);
        cx.notify();
    }

    /// The row a right press is on.
    pub fn right_clicked_index(&self) -> Option<IndexPath> {
        self.right_clicked
    }

    /// Ask the delegate for more rows when the entries in view reach `visible_end` near the end.
    fn load_more_if_needed(
        &mut self,
        visible_end: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let threshold = self.delegate.load_more_threshold();
        if visible_end < self.rows.len().saturating_sub(threshold) || !self.delegate.has_more(cx) {
            return;
        }
        self.loading_more = cx.spawn_in(window, async move |list, cx| {
            _ = list.update_in(cx, |list, window, cx| list.delegate.load_more(window, cx));
        });
    }

    /// Measures one row, one header and one footer, and lays the sections out again when a count or a size changed.
    fn prepare_rows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sections = self.delegate.sections_count(cx).max(1);
        let space = size(AvailableSpace::MinContent, AvailableSpace::MinContent);
        let mut measured = MeasuredEntrySize::default();
        let sample = self.first_row(cx);
        let individual = sample.is_some() && self.delegate.variable_item_height(cx);
        if let Some(ix) = sample {
            let available = if individual {
                let width = self
                    .viewport
                    .unwrap_or_else(|| window.viewport_size())
                    .width;
                size(AvailableSpace::Definite(width), AvailableSpace::MinContent)
            } else {
                space
            };
            measured.item_size = self
                .row(ix, window, cx)
                .layout_as_root(available, window, cx);
            if let AvailableSpace::Definite(width) = available.width {
                measured.item_size = size(width, measured.item_size.height.max(gpui::px(1.)));
            }
        }
        let section = sample.map_or(0, |ix| ix.section);
        let header = self
            .delegate
            .render_section_header(section, window, cx)
            .map(IntoElement::into_any_element);
        if let Some(mut header) = header {
            measured.section_header_size = header.layout_as_root(space, window, cx);
        }
        let footer = self
            .delegate
            .render_section_footer(section, window, cx)
            .map(IntoElement::into_any_element);
        if let Some(mut footer) = footer {
            measured.section_footer_size = footer.layout_as_root(space, window, cx);
        }
        let delegate = &self.delegate;
        self.rows
            .prepare_if_needed(sections, measured, cx, |section, cx| {
                delegate.items_count(section, cx)
            });
        if individual {
            self.measure_variable(measured, window, cx);
        } else {
            self.measurements = None;
        }
        if self.is_multiple() && self.selection.resize(self.rows.items_count()) {
            self.selection.emit(cx);
        }
    }

    /// The row at `ix` in its place: a list item to a screen reader, with where it stands, chosen by a press.
    fn row(
        &mut self,
        ix: IndexPath,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let disabled = self.delegate.is_item_disabled(ix, cx);
        let label = self.delegate.item_accessibility_label(ix, cx);
        let position = self.rows.item_position_of(&ix).unwrap_or(ix.row + 1);
        let count = self.rows.items_count();
        let selected = !disabled
            && if self.is_multiple() {
                self.selection
                    .model()
                    .is_row_selected(position - 1, || self.delegate.item_key(ix, cx))
            } else {
                self.selected.is_some_and(|at| at.eq_row(ix))
            };
        let row = div()
            .id(SharedString::from(format!("list-item-{ix}")))
            .role(Role::ListItem)
            .when_some(label, gpui::StatefulInteractiveElement::aria_label)
            .aria_position_in_set(position)
            .aria_size_of_set(count)
            .aria_selected(selected)
            .w_full()
            .relative()
            .overflow_hidden()
            .children(
                making(selected, cx, |cx| self.delegate.render_item(ix, window, cx))
                    .map(|item| item.selected(selected)),
            )
            .when(!disabled, |row| {
                row.on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, window, cx| {
                        this.set_right_clicked_index(Some(ix), window, cx);
                    }),
                )
            })
            .when(self.selectable && !disabled, |row| {
                row.cursor_pointer().on_click(cx.listener(
                    move |this, event: &ClickEvent, window, cx| {
                        if this.is_multiple() {
                            this.focus(window, cx);
                            let double = event.click_count() >= 2;
                            let pick = if double {
                                Pick::Only
                            } else {
                                Pick::from_modifiers(event.modifiers(), cx)
                            };
                            this.pick(ix, pick, window, cx);
                            if !double {
                                return;
                            }
                        } else {
                            this.selected = Some(ix);
                        }
                        this.on_confirm(
                            &Confirm {
                                secondary: !this.is_multiple() && event.modifiers().secondary(cx),
                            },
                            window,
                            cx,
                        );
                    },
                ))
            });
        if disabled {
            crate::a11y::disabled(row).into_any_element()
        } else {
            row.into_any_element()
        }
    }

    fn entries(
        &mut self,
        rows: &RowsCache,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::Div> {
        rows.entries(range)
            .map(|entry| {
                div().children(match entry {
                    RowEntry::Entry(ix) => Some(self.row(ix, window, cx)),
                    RowEntry::SectionHeader(section) => self
                        .delegate
                        .render_section_header(section, window, cx)
                        .map(IntoElement::into_any_element),
                    RowEntry::SectionFooter(section) => self
                        .delegate
                        .render_section_footer(section, window, cx)
                        .map(IntoElement::into_any_element),
                })
            })
            .collect()
    }

    fn accessible_rows(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.rows.clone();
        let items = self.entries(&rows, 0..rows.len(), window, cx);
        let scroll = self.scroll.base_handle();
        div()
            .id("rows")
            .relative()
            .flex_1()
            .min_h_0()
            .size_full()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .track_scroll(scroll)
            .children(items.into_iter().map(gpui::Styled::flex_none))
            .when(!self.options.scrollbar_hidden, |view| {
                view.child(
                    Scrollbar::vertical(scroll)
                        .id("scrollbar")
                        .viewport_from_layout(),
                )
            })
    }

    /// The rows in view, drawn one under another, with a scrollbar over their right edge.
    fn rows_view(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.rows.clone();
        let scroll = self.scroll.clone();
        let scrollbar = !self.options.scrollbar_hidden;
        let sizes = self
            .measurements
            .as_ref()
            .map_or_else(|| rows.entries_sizes(), |m| m.entries.clone());
        div()
            .when(self.measurements.is_some(), |view| {
                let entity = cx.weak_entity();
                view.on_prepaint(move |bounds, window, cx| {
                    _ = entity.update(cx, |list, cx| list.remember_size(bounds.size, window, cx));
                })
            })
            .relative()
            .flex_1()
            .min_h_0()
            .size_full()
            .overflow_hidden()
            .child(
                v_virtual_list(
                    cx.entity(),
                    "rows",
                    sizes,
                    move |list, range: Range<usize>, window, cx| {
                        list.load_more_if_needed(range.end, window, cx);
                        list.entries(&rows, range, window, cx)
                    },
                )
                .with_item_to_measure_index(self.rows.first_entry_position().unwrap_or(0))
                .track_scroll(&scroll),
            )
            .when(scrollbar, |view| {
                view.child(
                    Scrollbar::vertical(&scroll)
                        .id("scrollbar")
                        .viewport_from_layout(),
                )
            })
    }
}

impl<D: ListDelegate> Focusable for ListState<D> {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        if self.searchable {
            self.query.focus_handle(cx)
        } else {
            self.focus_handle.clone()
        }
    }
}

impl<D: ListDelegate> EventEmitter<ListEvent> for ListState<D> {}

impl<D: ListDelegate> Render for ListState<D> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // With a search field, the field is the list's stop in the tab order.
        let _ = self.focus_handle.clone().tab_stop(!self.searchable);
        self.prepare_rows(window, cx);
        let accessible =
            self.options.expose_all_rows && window.is_a11y_active() && !self.delegate.has_more(cx);
        if let Some((ix, strategy)) = self.deferred_scroll.take()
            && let Some(at) = self.rows.position_of(&ix)
        {
            if accessible {
                self.scroll.base_handle().scroll_to_item(at);
            } else {
                self.scroll.scroll_to_item(at, strategy);
            }
        }
        let theme = *cx.theme();
        let options = self.options.clone();
        if let Some(placeholder) = options.search_placeholder.clone() {
            self.query.update(cx, |input, cx| {
                input.set_placeholder(placeholder, window, cx);
            });
        }
        let keyboard = focus_visible(&self.focus_handle, window);
        let empty = self.rows.items_count() == 0;
        let multiple = self.selectable && self.is_multiple();
        div()
            .id("list")
            .key_context(CONTEXT)
            .track_focus(&self.focus_handle)
            .role(Role::List)
            .when_some(options.accessibility_label, |list, label| {
                list.aria_label(label)
            })
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .on_action(cx.listener(Self::on_select_up))
            .on_action(cx.listener(Self::on_select_down))
            .on_action(cx.listener(Self::on_confirm))
            .on_action(cx.listener(Self::on_cancel))
            .when(multiple, |list| {
                list.on_action(cx.listener(|this, _: &ExtendSelectionUp, window, cx| {
                    this.extend(false, window, cx);
                }))
                .on_action(cx.listener(|this, _: &ExtendSelectionDown, window, cx| {
                    this.extend(true, window, cx);
                }))
                .on_action(cx.listener(|this, _: &SelectAll, _, cx| this.select_all(cx)))
            })
            .when(self.searchable, |list| {
                list.child(
                    div()
                        .flex_none()
                        .pad(Space::Tight)
                        .rule(Side::Bottom, Tone::Hair, &theme)
                        .child(
                            Input::new(&self.query)
                                .prefix(IconName::Search)
                                .cleanable(true)
                                .with_size(match options.size {
                                    Size::Large => Size::Medium,
                                    _ => Size::Small,
                                }),
                        ),
                )
            })
            .map(|list| {
                if self.delegate.loading(cx) {
                    list.child(
                        div()
                            .flex_none()
                            .child(self.delegate.render_loading(window, cx).into_any_element()),
                    )
                } else if let Some(initial) = (self.searchable
                    && self.query.read(cx).value().is_empty())
                .then(|| self.delegate.render_initial(window, cx))
                .flatten()
                {
                    list.child(initial)
                } else if empty {
                    list.child(
                        div()
                            .flex_none()
                            .pad(Space::Near)
                            .step(Step::Body)
                            .tone(Tone::Muted, &theme)
                            .child(self.delegate.render_empty(window, cx).into_any_element()),
                    )
                } else if accessible {
                    list.child(self.accessible_rows(window, cx))
                } else {
                    list.child(self.rows_view(cx))
                }
            })
            .when(self.right_clicked.is_some(), |list| {
                // The next press anywhere ends the right press, as GPUI Kit's does.
                list.on_any_mouse_down(cx.listener(|this, _, window, cx| {
                    this.set_right_clicked_index(None, window, cx);
                }))
            })
            .when(keyboard, |list| {
                list.child(focus_ring(Cut::default(), theme.ring()))
            })
            .map(crate::a11y::brought_into_view)
            .map(|list| crate::a11y::multiselectable(multiple, list))
    }
}

/// A list of many rows, GPUI Kit's `List`: draws the rows of a [`ListState`] in view, one under another.
/// Delegates can opt into [`ListDelegate::variable_item_height`] for content that wraps. A search field stands over the rows when the state
/// is [`ListState::searchable`], and a scrollbar over their right edge. It fills the box it is given.
#[derive(IntoElement)]
pub struct List<D: ListDelegate> {
    state: Entity<ListState<D>>,
    options: Options,
    style: gpui::StyleRefinement,
}

impl<D: ListDelegate> List<D> {
    /// The rows of `state`.
    pub fn new(state: &Entity<ListState<D>>) -> Self {
        Self {
            state: state.clone(),
            options: Options::default(),
            style: gpui::StyleRefinement::default(),
        }
    }

    /// Whether a scrollbar shows over the rows' right edge while they scroll; it does unless told.
    #[must_use]
    pub fn scrollbar_visible(mut self, visible: bool) -> Self {
        self.options.scrollbar_hidden = !visible;
        self
    }

    /// Draw the whole finite list while assistive technology is active, so offscreen
    /// rows are available to the screen reader. Paged lists stay virtualized.
    #[must_use]
    pub fn render_all_for_accessibility(mut self, enabled: bool) -> Self {
        self.options.expose_all_rows = enabled;
        self
    }

    /// What the search field shows while it is empty; "Search" unless told.
    #[must_use]
    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.options.search_placeholder = Some(placeholder.into());
        self
    }

    /// What a screen reader reads for the list as a whole.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.options.accessibility_label = Some(label.into());
        self
    }
}

/// The size of the search field: small unless the list is large.
impl<D: ListDelegate> Sizable for List<D> {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.options.size = size.into();
        self
    }
}

impl<D: ListDelegate> RenderOnce for List<D> {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = self.options;
        self.state.update(cx, |state, _| state.options = options);
        div()
            .size_full()
            .refine_style(&self.style)
            .child(self.state)
    }
}

/// The box round the rows, refined after its own look, as GPUI Kit's.
impl<D: ListDelegate> gpui::Styled for List<D> {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Entity, IntoElement, Modifiers, ParentElement as _, Render,
        Styled as _, TestAppContext, VisualTestContext, Window, div, px,
    };
    use saseon_kit::test::TestWindowExt as _;

    use super::{List, ListEvent, ListState};
    use crate::IndexPath;
    use crate::list::{ListDelegate, ListItem};
    use crate::theme::{ActiveTheme as _, Scheme, Theme, ThemeMode};

    /// Forty releases, newest first, narrowed by a search.
    struct Releases {
        shown: Vec<usize>,
        selected: Option<IndexPath>,
        chosen: Option<usize>,
    }

    impl Releases {
        fn new() -> Self {
            Self {
                shown: (1..=40).rev().collect(),
                selected: None,
                chosen: None,
            }
        }
    }

    impl ListDelegate for Releases {
        type Item = ListItem;

        fn perform_search(
            &mut self,
            query: &str,
            _: &mut Window,
            _: &mut Context<ListState<Self>>,
        ) -> gpui::Task<()> {
            self.shown = (1..=40)
                .rev()
                .filter(|minor| format!("0.{minor}.0").contains(query))
                .collect();
            gpui::Task::ready(())
        }

        fn items_count(&self, _: usize, _: &gpui::App) -> usize {
            self.shown.len()
        }

        fn render_item(
            &mut self,
            ix: IndexPath,
            _: &mut Window,
            _: &mut Context<ListState<Self>>,
        ) -> Option<ListItem> {
            let minor = self.shown.get(ix.row)?;
            Some(ListItem::new(format!("item-{}", ix.row)).title(format!("Version 0.{minor}.0")))
        }

        fn set_selected_index(
            &mut self,
            ix: Option<IndexPath>,
            _: &mut Window,
            _: &mut Context<ListState<Self>>,
        ) {
            self.selected = ix;
        }

        fn confirm(&mut self, _: bool, _: &mut Window, _: &mut Context<ListState<Self>>) {
            self.chosen = self.selected.and_then(|ix| self.shown.get(ix.row).copied());
        }
    }

    struct Probe {
        list: Entity<ListState<Releases>>,
        heard: Vec<ListEvent>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let list = cx.new(|cx| ListState::new(Releases::new(), window, cx).searchable(true));
            cx.subscribe(&list, |probe: &mut Self, _, event: &ListEvent, _| {
                probe.heard.push(event.clone());
            })
            .detach();
            Self {
                list,
                heard: Vec::new(),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p(px(8.)).bg(cx.theme().ground()).child(
                div()
                    .h(px(220.))
                    .bg(cx.theme().panel())
                    .child(List::new(&self.list).accessibility_label("Releases")),
            )
        }
    }

    crate::test::states!(
        Probe::new,
        (260., 236.),
        ["item-0", "item-1", "item-3", "item-4"]
    );

    fn opened(cx: &mut TestAppContext) -> (Entity<Probe>, VisualTestContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(260.), px(236.)));
        window.run_until_parked();
        (probe, window)
    }

    fn chosen(probe: &Entity<Probe>, window: &VisualTestContext) -> Option<usize> {
        probe.read_with(window, |probe, cx| probe.list.read(cx).delegate().chosen)
    }

    #[gpui::test]
    fn the_keys_go_along_the_rows_and_choose(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        let selected = probe.read_with(&window, |probe, cx| probe.list.read(cx).selected_index());
        assert_eq!(selected, Some(IndexPath::new(1)));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(chosen(&probe, &window), Some(39));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        let heard = probe.read_with(&window, |probe, _| probe.heard.clone());
        assert_eq!(
            heard,
            [
                ListEvent::Select(IndexPath::new(0)),
                ListEvent::Select(IndexPath::new(1)),
                ListEvent::Confirm(IndexPath::new(1)),
                ListEvent::Cancel,
            ]
        );
    }

    #[gpui::test]
    fn typing_narrows_the_rows_and_the_pointer_chooses(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        window.update(|window, cx| window.press("tab", cx));
        window.simulate_input("0.3");
        window.run_until_parked();
        let shown = probe.read_with(&window, |probe, cx| {
            probe.list.read(cx).delegate().shown.len()
        });
        // 0.30.0 to 0.39.0, and 0.3.0.
        assert_eq!(shown, 11);
        let second = window.debug_bounds("item-1").expect("drawn").center();
        window.simulate_click(second, Modifiers::none());
        window.run_until_parked();
        assert_eq!(chosen(&probe, &window), Some(38));
    }

    #[gpui::test]
    fn a_long_list_draws_only_the_rows_in_view(cx: &mut TestAppContext) {
        let (_, mut window) = opened(cx);
        assert!(window.debug_bounds("item-0").is_some());
        assert!(window.debug_bounds("item-30").is_none());
    }
}
