//! A tree with one keyboard focus. The owner supplies the visible branches, selection and order.
//! The list builds the rows in its viewport. During a drag it also checks the source and the target
//! group, whose own rows may have scrolled out of view.

use std::{
    borrow::Cow,
    cell::{Cell, OnceCell, RefCell},
    cmp::Ordering,
    collections::HashMap,
    rc::Rc,
};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, ElementId, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, KeyboardButton, KeyboardClickEvent, ListOffset, ListState,
    Modifiers, MouseButton, ParentElement as _, Pixels, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, list, point,
    prelude::FluentBuilder as _, px, size,
};
use gpui_base::{
    ElementExt as _, LayoutDirection, LogicalStyledExt as _, StyledExt as _, TestSupportExt as _,
};

use super::{SidebarMenu, SidebarMenuItem, Suffix, reorder};
use crate::Sizable as _;
use crate::draw::{Chamfer, Fade, Outline, ROW_HOVER, chosen_plate, focus_visible, hover_plate};
use crate::hover::Hover;
use crate::icon::{Icon, IconName};
use crate::menu::{ShowContextMenu, context_menu};
use crate::scroll::ScrollableElement as _;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Tone};
use crate::tooltip::{Placement, tooltip_on};

/// A change to a menu's selection. Explicit item ids survive filtering and reordering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SidebarSelect {
    /// Add or remove the item clicked with Command or Control.
    Toggle(ElementId),
    /// Extend from the anchor to the clicked row.
    Range {
        /// Last item in the range.
        to: ElementId,
        /// Retain items outside the range.
        add: bool,
    },
    /// Move the focused end of the selection with Shift and an arrow.
    Step {
        /// Row the keyboard was on.
        from: ElementId,
        /// Row the keyboard moved to.
        to: ElementId,
    },
    /// Select all visible, selectable items.
    All,
}

pub(super) type Select = Rc<dyn Fn(&SidebarSelect, &mut Window, &mut App)>;
type Open = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(Clone, Default)]
pub(super) struct Details {
    description: Option<SharedString>,
    spoken: Option<SharedString>,
    sign: Option<Icon>,
    inset: Pixels,
    label: Option<Suffix>,
    actions: Option<Suffix>,
    selected: Option<bool>,
    expanded: Option<bool>,
    expandable: Option<bool>,
    inline: bool,
    disclosure: Option<SharedString>,
    changed: Option<Open>,
    reorder: Option<reorder::Move>,
}

impl SidebarMenuItem {
    fn more(&mut self) -> &mut Details {
        self.details.get_or_insert_with(Default::default)
    }

    /// A second, quieter line beneath the label.
    #[must_use]
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.more().description = Some(text.into());
        self
    }

    /// An icon at the start of the second line.
    #[must_use]
    pub fn description_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.more().sign = Some(icon.into());
        self
    }

    /// How far in the second line begins, to stand under words that come after a mark.
    #[must_use]
    pub fn description_inset(mut self, inset: Pixels) -> Self {
        self.more().inset = inset;
        self
    }

    /// Describe the item to assistive technology without changing its name.
    #[must_use]
    pub fn accessibility_description(mut self, description: impl Into<SharedString>) -> Self {
        self.more().spoken = Some(description.into());
        self
    }

    /// Replace the visible label, keeping its text as the accessible name.
    #[must_use]
    pub fn label_content<E: IntoElement>(
        mut self,
        draw: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.more().label = Some(Rc::new(move |window, cx| {
            draw(window, cx).into_any_element()
        }));
        self
    }

    /// Actions shown in the suffix slot under the pointer and on keyboard focus. A button that the
    /// [`suffix`](Self::suffix) has too, under the same id, is one button: it takes a press that began before
    /// the actions came. A button keeps its press, while a count or the space between buttons still
    /// belongs to the row.
    #[must_use]
    pub fn actions<E: IntoElement>(
        mut self,
        draw: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.more().actions = Some(Rc::new(move |window, cx| {
            draw(window, cx).into_any_element()
        }));
        self
    }

    /// Opt into multiple selection. The active page remains independent of the selected set.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.more().selected = Some(selected);
        self
    }

    /// Whether the item has a disclosure control, including when children are loaded on demand.
    #[must_use]
    pub fn expandable(mut self, expandable: bool) -> Self {
        self.more().expandable = Some(expandable);
        self
    }

    /// Supply the open state. Pair with [`Self::on_open_change`] to keep it in the host.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.more().expanded = Some(open);
        self
    }

    /// Put the disclosure arrow before the icon and label.
    #[must_use]
    pub fn inline_caret(mut self, inline: bool) -> Self {
        self.more().inline = inline;
        self
    }

    /// The accessible name for a disclosure button independent of the row's main action.
    #[must_use]
    pub fn disclosure_label(mut self, name: impl Into<SharedString>) -> Self {
        self.more().disclosure = Some(name.into());
        self
    }

    /// Report changes from the arrow, the row and the keyboard.
    #[must_use]
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.more().changed = Some(Rc::new(change));
        self
    }

    /// Let the row be dragged among its siblings, and accept a drop of one of them. The callback receives
    /// the dragged sibling's id and whether it landed after this row.
    ///
    /// The row and the rows it shows take a drop as one group: before the row or after the last of them,
    /// whichever is nearer. The insertion line stands at that end, and the drop does nothing while the end is
    /// out of view. A group never lands inside another one, and a row never leaves its parent or its menu. A
    /// disabled row and one without this callback stay where they are and accept no drop. If the outline
    /// changes during a drag, the dragged id must still be movable under the same parent. Give ordinary
    /// items a stable [id](Self::id) when their positions can change.
    #[must_use]
    pub fn on_reorder(
        mut self,
        change: impl Fn(&ElementId, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.more().reorder = Some(Rc::new(change));
        self
    }
}

/// State retained when an item scrolls out of view.
struct State {
    focus: FocusHandle,
    area: reorder::Area,
    current: Option<(usize, ElementId)>,
    reveal: Cell<bool>,
    hovered: Option<ElementId>,
    actions: RefCell<HashMap<ElementId, FocusHandle>>,
    opened: HashMap<ElementId, bool>,
}

/// Navigation data for one visible row in a tree the caller has already expanded.
/// The label, icons, actions and styles are requested separately when the row enters the viewport.
#[derive(Clone)]
pub struct SidebarRow {
    id: ElementId,
    parent: Option<usize>,
    depth: usize,
    expansion: Option<bool>,
    active: bool,
    disabled: bool,
    selectable: bool,
}

impl SidebarRow {
    /// Start a row at the given nesting level. The previous row at a lower level is the parent.
    pub fn new(id: impl Into<ElementId>, level: usize) -> Self {
        Self {
            id: id.into(),
            parent: None,
            depth: level,
            expansion: None,
            active: false,
            disabled: false,
            selectable: false,
        }
    }

    /// Start keyboard navigation here if the menu has no remembered row.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Pass this row by when navigating.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Allow the keyboard and pointer to include this row in a multiple selection.
    #[must_use]
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Whether the row shows its descendants. Leave unset for a leaf.
    #[must_use]
    pub fn expanded(mut self, expanded: Option<bool>) -> Self {
        self.expansion = expanded;
        self
    }
}

/// A reusable outline in display order. Collect new rows only when the order,
/// visible branches or navigation flags change. Scrolling shares the outline.
#[derive(Clone, Default)]
pub struct SidebarRows {
    rows: Rc<[SidebarRow]>,
    initial: Option<usize>,
}

impl FromIterator<SidebarRow> for SidebarRows {
    fn from_iter<T: IntoIterator<Item = SidebarRow>>(rows: T) -> Self {
        let iter = rows.into_iter();
        let mut indices = Vec::with_capacity(iter.size_hint().0);
        let mut path: Vec<(usize, usize)> = Vec::new();
        for mut row in iter {
            while path.last().is_some_and(|&(level, _)| level >= row.depth) {
                path.pop();
            }
            row.parent = path.last().map(|&(_, ix)| ix);
            path.push((row.depth, indices.len()));
            row.depth = path.len() - 1;
            indices.push(row);
        }
        Self::indexed(indices)
    }
}

impl SidebarRows {
    fn indexed(rows: Vec<SidebarRow>) -> Self {
        let initial = rows
            .iter()
            .position(|r| r.active && !r.disabled)
            .or_else(|| rows.iter().position(|r| !r.disabled));
        Self {
            rows: rows.into(),
            initial,
        }
    }
}

type Build = Rc<dyn Fn(usize, &Window, &App) -> SidebarMenuItem>;

#[derive(Clone)]
pub(super) struct Source {
    index: SidebarRows,
    build: Build,
}

struct Tree {
    state: Entity<State>,
    drawn: reorder::Drawn,
    movable: OnceCell<bool>,
    rows: Rc<[SidebarRow]>,
    initial: Option<usize>,
    source: Option<Source>,
    items: Vec<SidebarMenuItem>,
    current_bounds: Cell<Bounds<Pixels>>,
    context: Entity<context_menu::State>,
    focus: FocusHandle,
    select: Option<Select>,
    selecting: bool,
    scroll: Option<ListState>,
    collapsed: bool,
}

impl SidebarMenu {
    /// Draw an already expanded outline lazily. The outline controls navigation,
    /// including which rows are disabled, selectable, active or expanded. The
    /// callback supplies the appearance and actions of an individual row.
    /// Use [`Self::track_scroll`] to draw only the viewport, and [`Self::selecting`]
    /// to show multiple selections. Additional ordinary children follow the outline.
    pub fn from_rows(
        index: SidebarRows,
        build: impl Fn(usize, &Window, &App) -> SidebarMenuItem + 'static,
    ) -> Self {
        Self {
            source: Some(Source {
                index,
                build: Rc::new(build),
            }),
            ..Self::default()
        }
    }

    /// Report selection requests, leaving the selected ids with the host.
    #[must_use]
    pub fn on_select(
        mut self,
        select: impl Fn(&SidebarSelect, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.select = Some(Rc::new(select));
        self
    }

    /// Another group may contain selected rows. Only selected rows are announced in this mode.
    #[must_use]
    pub fn selecting(mut self, selecting: bool) -> Self {
        self.selecting = selecting;
        self
    }

    /// Virtualize individual rows, including the visible children of expanded items.
    #[must_use]
    pub fn track_scroll(mut self, scroll: &ListState) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }

    pub(super) fn render_tree(
        self,
        id: ElementId,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let state = window.use_keyed_state((id.clone(), "tree"), cx, |_, cx| State {
            focus: cx.focus_handle().tab_stop(true),
            area: Rc::default(),
            current: None,
            reveal: Cell::default(),
            hovered: None,
            actions: RefCell::default(),
            opened: HashMap::new(),
        });
        let focus = self.focus.unwrap_or_else(|| state.read(cx).focus.clone());
        let mut index = self
            .source
            .as_ref()
            .map_or_default(|source| source.index.clone());
        let mut items = Vec::with_capacity(self.items.len());
        if !self.items.is_empty() {
            let mut rows = index.rows.to_vec();
            flatten(
                self.items,
                &mut rows,
                &mut items,
                &id,
                &state.read(cx).opened,
                self.collapsed,
            );
            index = SidebarRows::indexed(rows);
        }
        let selecting = self.selecting
            || items.iter().any(|item| {
                item.details
                    .as_ref()
                    .is_some_and(|m| m.selected == Some(true))
            });
        let menu = Rc::new(Tree {
            state,
            drawn: reorder::Drawn::default(),
            movable: OnceCell::new(),
            rows: index.rows,
            initial: index.initial,
            source: self.source,
            items,
            current_bounds: Cell::default(),
            context: window.use_keyed_state((id.clone(), "context"), cx, |_, _| {
                context_menu::State::default()
            }),
            focus,
            select: self.select,
            selecting,
            scroll: self.scroll,
            collapsed: self.collapsed,
        });
        let keys = menu.clone();
        let commands = menu.clone();
        let focus = menu.focus.clone();
        let mut frame = div()
            .id(id)
            .role(Role::Tree)
            .when_some(self.name, gpui::StatefulInteractiveElement::aria_label)
            .on_key_down(move |key, window, cx| keys.key(key, window, cx))
            .on_action(move |_: &ShowContextMenu, window, cx| {
                commands.show_menu(window, cx);
            })
            .when_some(menu.select.clone(), |tree, select| {
                tree.on_action(move |_: &crate::input::SelectAll, window, cx| {
                    if !focus.is_focused(window) {
                        cx.propagate();
                        return;
                    }
                    select(&SidebarSelect::All, window, cx);
                    cx.stop_propagation();
                })
            })
            .flex()
            .flex_col();
        let current = menu.current(cx);
        // A popup in a row's action slot may own focus after the pointer
        // leaves. Allocate a group only for an action strip we actually draw.
        let state = menu.state.read(cx);
        state.actions.borrow_mut().retain(|id, scope| {
            state.hovered.as_ref() == Some(id)
                || current.is_some_and(|ix| menu.rows[ix].id == *id)
                || scope.contains_focused(window, cx)
        });
        if let Some(scroll) = &menu.scroll {
            resize(scroll, menu.rows.len());
            let tree = menu.clone();
            let body = list(scroll.clone(), move |ix, window, cx| {
                tree.row(ix, current, window, cx)
            })
            .size_full();
            frame = reorder::scroll(frame, scroll, menu.state.entity_id(), window.current_view())
                .relative()
                .min_h_0()
                .flex_1()
                .overflow_hidden()
                .child(body)
                .when_some(current.filter(|_| state.reveal.get()), |frame, ix| {
                    let tree = menu.clone();
                    let scroll = scroll.clone();
                    frame.on_prepaint(move |_, window, cx| {
                        // Normally the row requests autoscroll itself. A
                        // toolbar can shrink the viewport in the same frame
                        // and leave that row outside the virtualized list.
                        if tree.state.read(cx).reveal.replace(false) {
                            window.defer(cx, move |_, cx| {
                                if tree.current(cx) == Some(ix) {
                                    scroll.scroll_to_reveal_item(ix);
                                    cx.notify(tree.state.entity_id());
                                }
                            });
                        }
                    })
                })
                .vertical_scrollbar(scroll);
        } else {
            frame = frame
                .gap_by(Space::Hair)
                .children((0..menu.rows.len()).map(|ix| menu.row(ix, current, window, cx)));
        }
        // After the rows, whose places it reads.
        if cx.has_active_drag() {
            let tree = menu.clone();
            frame = frame.child(reorder::target(
                menu.state.read(cx).area.clone(),
                move |drag, window, cx| tree.landing(drag, window, cx),
            ));
        }
        // Keep an open menu and its focus alive if its row scrolls out of view.
        frame = frame.children(menu.context.read(cx).overlay());
        let multi = menu.select.is_some();
        let frame = frame
            .refine_style(&self.style)
            .test_support()
            .track_focus(&menu.focus);
        crate::a11y::multiselectable(multi, frame).into_any_element()
    }
}

pub(super) fn resize(list: &ListState, count: usize) {
    if list.item_count() != count {
        let top = list.logical_scroll_top();
        let old = list.item_count();
        if old == 0 {
            list.reset_with_uniform_height(count, px(super::ROW));
            return;
        }
        let common = count.min(old);
        list.splice(common..old, count - common);
        list.scroll_to(top);
    }
}

/// Resolve the visible order without constructing the contents of each item. Keep
/// the traversal iterative so a deeply nested outline does not consume the stack.
fn flatten(
    items: Vec<SidebarMenuItem>,
    rows: &mut Vec<SidebarRow>,
    content: &mut Vec<SidebarMenuItem>,
    menu: &ElementId,
    opened: &HashMap<ElementId, bool>,
    collapsed: bool,
) {
    let mut stack = vec![(None, items.into_iter())];
    while let Some((parent, children)) = stack.last_mut() {
        let Some(mut item) = children.next() else {
            stack.pop();
            continue;
        };
        let parent = *parent;
        let depth = stack.len() - 1;
        let index = rows.len();
        let id = item
            .id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{menu}-{index}")).into());
        let detail = item.details.as_deref();
        let expandable = !collapsed
            && detail
                .and_then(|m| m.expandable)
                .unwrap_or(!item.children.is_empty());
        let open = expandable
            && detail.and_then(|m| m.expanded).unwrap_or_else(|| {
                item.request_open || opened.get(&id).copied().unwrap_or(item.default_open)
            });
        if open && !item.children.is_empty() {
            stack.push((Some(index), std::mem::take(&mut item.children).into_iter()));
        }
        rows.push(SidebarRow {
            id,
            parent,
            depth,
            active: item.active,
            disabled: item.disabled,
            selectable: item.id.is_some() && detail.is_some_and(|m| m.selected.is_some()),
            expansion: expandable.then_some(open),
        });
        content.push(item);
    }
}

impl Tree {
    fn item(&self, index: usize, window: &Window, cx: &App) -> Cow<'_, SidebarMenuItem> {
        let offset = if let Some(source) = &self.source {
            if index < source.index.rows.len() {
                return Cow::Owned((source.build)(index, window, cx));
            }
            source.index.rows.len()
        } else {
            0
        };
        Cow::Borrowed(&self.items[index - offset])
    }

    /// Follow an id across edits to the outline. Scrolling alone leaves its index intact.
    fn enabled_index(&self, index: usize, id: &ElementId) -> Option<usize> {
        if let Some(row) = self.rows.get(index)
            && &row.id == id
        {
            return (!row.disabled).then_some(index);
        }
        self.rows
            .iter()
            .position(|row| &row.id == id && !row.disabled)
    }

    fn current(&self, cx: &App) -> Option<usize> {
        self.state
            .read(cx)
            .current
            .as_ref()
            .and_then(|(index, id)| self.enabled_index(*index, id))
            .or(self.initial)
    }

    fn remember(&self, index: usize, cx: &mut App) {
        let row = &self.rows[index];
        if self
            .state
            .read(cx)
            .current
            .as_ref()
            .is_none_or(|(ix, id)| *ix != index || *id != row.id)
        {
            self.state.update(cx, |state, cx| {
                state.current = Some((index, row.id.clone()));
                cx.notify();
            });
        }
    }

    fn disclose(&self, index: usize, open: bool, window: &mut Window, cx: &mut App) {
        let row = &self.rows[index];
        if row.expansion.is_none_or(|was| was == open) || row.disabled {
            return;
        }
        let item = self.item(index, window, cx);
        let details = item.details.as_deref();
        if self
            .source
            .as_ref()
            .is_none_or(|source| index >= source.index.rows.len())
            && details.is_none_or(|details| details.expanded.is_none())
        {
            self.state.update(cx, |state, cx| {
                state.opened.insert(row.id.clone(), open);
                cx.notify();
            });
        }
        if let Some(change) = details.and_then(|m| m.changed.as_ref()) {
            change(&open, window, cx);
        }
    }

    fn show_menu(&self, window: &mut Window, cx: &mut App) {
        if self.focus.is_focused(window)
            && let Some(ix) = self.current(cx)
            && let Some(menu) = &self.item(ix, window, cx).context_menu
        {
            context_menu::open(
                &self.context,
                menu,
                Some(self.current_bounds.get().origin),
                window,
                cx,
            );
        } else {
            cx.propagate();
        }
    }

    fn activate(&self, index: usize, event: &ClickEvent, window: &mut Window, cx: &mut App) {
        let row = &self.rows[index];
        if row.disabled {
            return;
        }
        self.remember(index, cx);
        self.state.read(cx).reveal.set(true);
        self.focus.focus(window, cx);
        let modifiers = event.modifiers();
        if let Some(select) = &self.select
            && row.selectable
        {
            let add = modifiers.secondary(cx);
            if modifiers.shift {
                select(
                    &SidebarSelect::Range {
                        to: row.id.clone(),
                        add,
                    },
                    window,
                    cx,
                );
                return;
            }
            if add {
                select(&SidebarSelect::Toggle(row.id.clone()), window, cx);
                return;
            }
        }
        let item = self.item(index, window, cx);
        if item.click_to_toggle || item.click_to_open {
            self.disclose(
                index,
                item.click_to_open || row.expansion != Some(true),
                window,
                cx,
            );
        }
        if let Some(action) = &item.on_click {
            action(event, window, cx);
        }
    }

    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        if !self.focus.is_focused(window) {
            return;
        }
        let Some(ix) = self.current(cx) else {
            return;
        };
        let modifiers = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let row = &self.rows[ix];
        let shift = modifiers == Modifiers::shift() && self.select.is_some();
        if key == "a"
            && modifiers == Modifiers::secondary_key(cx)
            && let Some(select) = &self.select
        {
            select(&SidebarSelect::All, window, cx);
        } else if !modifiers.modified() || shift && matches!(key, "up" | "down") {
            let enabled = |&i: &usize| {
                let next = &self.rows[i];
                !next.disabled && (!shift || next.selectable)
            };
            let rtl = LayoutDirection::global(cx).is_rtl();
            let target = match key {
                "up" => (0..ix).rev().find(enabled),
                "down" => (ix + 1..self.rows.len()).find(enabled),
                "home" => (0..self.rows.len()).find(enabled),
                "end" => (0..self.rows.len()).rev().find(enabled),
                "left" | "right" if (key == "right") != rtl => {
                    if row.expansion.is_none() {
                        return;
                    }
                    if row.expansion == Some(true) {
                        (ix + 1..self.rows.len())
                            .take_while(|&i| self.rows[i].depth > row.depth)
                            .find(enabled)
                    } else {
                        self.disclose(ix, true, window, cx);
                        None
                    }
                }
                "left" | "right" => {
                    if row.expansion == Some(true) {
                        self.disclose(ix, false, window, cx);
                        None
                    } else if let Some(parent) = row.parent {
                        Some(parent)
                    } else {
                        return;
                    }
                }
                "enter" | "space" => {
                    if !event.is_held {
                        let button = if key == "enter" {
                            KeyboardButton::Enter
                        } else {
                            KeyboardButton::Space
                        };
                        self.activate(
                            ix,
                            &ClickEvent::Keyboard(KeyboardClickEvent {
                                button,
                                bounds: self.current_bounds.get(),
                            }),
                            window,
                            cx,
                        );
                    }
                    None
                }
                _ => return,
            };
            if let Some(index) = target {
                self.remember(index, cx);
                self.state.read(cx).reveal.set(true);
                if let Some(scroll) = &self.scroll {
                    // Newly appended rows can have no height estimate until the first paint.
                    // Jump to an unmeasured item by index, then let prepaint refine its position.
                    if scroll.bounds_for_item(index).is_none() {
                        scroll.scroll_to(ListOffset {
                            item_ix: index,
                            offset_in_item: px(0.),
                        });
                    } else {
                        scroll.scroll_to_reveal_item(index);
                    }
                }
                if shift && let Some(select) = &self.select {
                    let to = self.rows[index].id.clone();
                    let from = if row.selectable {
                        row.id.clone()
                    } else {
                        to.clone()
                    };
                    select(&SidebarSelect::Step { from, to }, window, cx);
                }
            }
        } else {
            return;
        }
        window.prevent_default();
        cx.stop_propagation();
    }

    fn row(
        self: &Rc<Self>,
        ix: usize,
        current: Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let row = &self.rows[ix];
        let item = self.item(ix, window, cx);
        let details = item.details.as_deref();
        let theme = *cx.theme();
        let keyboard = current == Some(ix) && focus_visible(&self.focus, window);
        let hovered = self.state.read(cx).hovered.as_ref() == Some(&row.id);
        let selected = if self.selecting {
            details.is_some_and(|d| d.selected == Some(true))
        } else {
            row.active
        };
        let name = item
            .accessibility_label
            .clone()
            .unwrap_or_else(|| item.label.clone());
        let listen = self.clone();
        let measure = self.clone();
        let mut line = div()
            .id("sidebar-item")
            .debug_selector(|| row.id.to_string())
            .relative()
            .role(Role::TreeItem)
            .aria_label(name)
            .when_some(
                details.and_then(|detail| detail.spoken.clone()),
                gpui::StatefulInteractiveElement::aria_description,
            )
            .aria_selected(selected)
            .when(
                keyboard,
                gpui::StatefulInteractiveElement::aria_active_descendant,
            )
            .when_some(
                row.expansion,
                gpui::StatefulInteractiveElement::aria_expanded,
            )
            .flex_row_dir(cx)
            .items_center()
            .w_full()
            .min_w_0()
            .min_h(unit(super::ROW))
            .gap_by(Space::Near)
            .px(unit(8.))
            .step(Step::Body)
            .tone(Tone::Ink, &theme)
            .when(selected, |line| {
                line.child(chosen_plate(Chamfer::Key, 0., theme.panel2()))
            })
            .when(!row.disabled, |line| {
                let color = theme.hover(theme.panel());
                line.cursor_pointer()
                    .group(ROW_HOVER)
                    .child(hover_plate(Chamfer::Key, color))
                    .on_click(move |event, window, cx| listen.activate(ix, event, window, cx))
            })
            .when(row.disabled, |line| line.fade(Fade::Disabled))
            .when(keyboard, |line| {
                line.child(Outline::current(cx, Chamfer::Key, true).focus(theme.ring()))
            })
            .refine_style(&item.style);
        let inline = details.is_some_and(|details| details.inline);
        if row.expansion.is_some() && inline {
            line = line.child(self.caret(ix, &item, cx));
        }
        if let Some(icon) = &item.icon {
            line = line.child(icon.clone());
        }
        let action = details
            .and_then(|d| d.actions.as_ref())
            .filter(|_| !self.collapsed);
        if self.collapsed {
            line = line.justify_center().px_0();
        } else {
            line = line.child(Self::words(&item, window, cx));
            if let Some(action) = action {
                let group = {
                    let mut groups = self.state.read(cx).actions.borrow_mut();
                    if hovered || keyboard {
                        Some(
                            groups
                                .entry(row.id.clone())
                                .or_insert_with(|| cx.focus_handle())
                                .clone(),
                        )
                    } else {
                        groups
                            .get(&row.id)
                            .filter(|g| g.contains_focused(window, cx))
                            .cloned()
                    }
                };
                // One slot for both, so an element that is in each of them, such as a button that is
                // always there, stays the same one. A press that comes before the first frame under the
                // pointer would otherwise lose its button before the release.
                let slot = div()
                    .id("actions")
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        // A button has already prevented the default. Stop its press before the row
                        // tracks a click or a drag. Text and gaps leave the press to the row.
                        if window.default_prevented() {
                            cx.stop_propagation();
                        }
                    });
                if let Some(group) = group {
                    line = line.child(
                        slot.track_focus(&group)
                            .flex_none()
                            .child(action(window, cx)),
                    );
                } else if let Some(suffix) = &item.suffix {
                    line = line.child(slot.child(suffix(window, cx)));
                }
            } else if let Some(suffix) = &item.suffix {
                line = line.child(suffix(window, cx));
            }
            if row.expansion.is_some() && !inline {
                line = line.child(self.caret(ix, &item, cx));
            }
        }
        let tip = item
            .tooltip
            .clone()
            .or_else(|| self.collapsed.then(|| item.label.clone()));
        // A row has only one GPUI hover slot. Keep actions visible during a
        // press while the tip hides until the pointer leaves and comes back.
        let action_hover = action.map(|_| {
            let tree = self.clone();
            move |inside: &bool, _: &mut Window, cx: &mut App| tree.hover(ix, *inside, cx)
        });
        if let Some(tip) = tip {
            let hover = Hover::of((row.id.clone(), "hint"), window, cx);
            let shown = keyboard || hover.resting();
            line = match action_hover {
                Some(listener) => hover.listen_with(line, listener),
                None => hover.listen(line),
            };
            line = tooltip_on(line, tip, Placement::Right, shown);
        } else if let Some(listener) = action_hover {
            line = line.on_hover(listener);
        }
        let moved = details.and_then(|d| d.reorder.as_ref());
        if !row.disabled && moved.is_some() {
            line = reorder::attach(
                line,
                self.state.entity_id(),
                self.state.read(cx).area.clone(),
                self.parent(ix).cloned(),
                row.id.clone(),
                ix,
                item.label.clone(),
            );
        }
        let line = line.test_support();
        let row_content = if row.disabled {
            crate::a11y::disabled(line).into_any_element()
        } else if let Some(menu) = item.context_menu.clone() {
            let owner = self.clone();
            line.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                cx.stop_propagation();
                owner.remember(ix, cx);
                context_menu::open(&owner.context, &menu, Some(event.position), window, cx);
            })
            .into_any_element()
        } else {
            line.into_any_element()
        };
        let (current, dragging) = (current == Some(ix), cx.has_active_drag());
        div()
            .when(current || dragging, |container| {
                let moved = if dragging { moved.cloned() } else { None };
                super::measure_row(container, move |bounds, window, cx| {
                    if dragging {
                        measure.drawn.note(ix, bounds, moved.clone(), window);
                    }
                    if current {
                        measure.current_bounds.set(bounds);
                        if measure.state.read(cx).reveal.replace(false) {
                            window.request_autoscroll(bounds);
                        }
                    }
                })
            })
            .id(row.id.clone())
            .flex_none()
            .w_full()
            .min_w_0()
            .ps(self.inset(ix), cx)
            .child(row_content)
            .into_any_element()
    }

    /// The id of the row that `ix` is under.
    fn parent(&self, ix: usize) -> Option<&ElementId> {
        self.rows[ix].parent.map(|parent| &self.rows[parent].id)
    }

    /// How far the level of a row sets it in.
    fn inset(&self, ix: usize) -> Pixels {
        let steps = u16::try_from(self.rows[ix].depth.min(8)).unwrap_or(8);
        px(12. * f32::from(steps))
    }

    fn move_callback(&self, ix: usize, window: &Window, cx: &App) -> Option<reorder::Move> {
        self.drawn.callback(ix, || {
            self.item(ix, window, cx)
                .details
                .as_deref()?
                .reorder
                .clone()
        })
    }

    /// The source may have scrolled out of view. Check its id in the current outline.
    fn can_move(&self, drag: &reorder::Drag, window: &Window, cx: &App) -> bool {
        let Some(ix) = self.enabled_index(drag.index.get(), &drag.source) else {
            return false;
        };
        drag.index.set(ix);
        self.parent(ix) == drag.parent.as_ref() && self.move_callback(ix, window, cx).is_some()
    }

    /// Where a release at the pointer puts the dragged row. The sibling under the pointer and the rows it shows
    /// are one group, which takes the row at the end that is nearer in rows. That end has to be in view: the
    /// insertion line stands there.
    fn landing(&self, drag: &reorder::Drag, window: &Window, cx: &App) -> Option<reorder::Landing> {
        if drag.menu != self.state.entity_id() {
            return None;
        }
        let pointer = window.mouse_position().y;
        let (under, place) = self.drawn.at(pointer)?;
        // The target asks several times. Share the check only within this render, including
        // when the outline is reused but the app supplied a new row builder.
        if !*self.movable.get_or_init(|| self.can_move(drag, window, cx)) {
            return None;
        }
        let mut first = under;
        while self.parent(first) != drag.parent.as_ref() {
            first = self.rows[first].parent?;
        }
        let row = &self.rows[first];
        if row.disabled || row.id == drag.source {
            return None;
        }
        let moved = self.move_callback(first, window, cx)?;
        let next = (first + 1..self.rows.len())
            .find(|&ix| self.rows[ix].depth <= row.depth)
            .unwrap_or(self.rows.len());
        // Counted in rows, since the height of those out of view is not known. The row in the middle of an odd
        // number of them is parted at its own middle.
        let after = match (2 * (under - first) + 1).cmp(&(next - first)) {
            Ordering::Less => false,
            Ordering::Equal => pointer >= place.center().y,
            Ordering::Greater => true,
        };
        let (end, seam) = if after {
            (next - 1, next)
        } else {
            (first, first)
        };
        let place = self.drawn.get(end)?;
        // The line starts where the sibling does, not its last child.
        let out = self.inset(end) - self.inset(first);
        let mut line = Bounds::new(
            point(place.left(), self.drawn.seam(seam)?),
            size(place.size.width + out, reorder::LINE),
        );
        if !LayoutDirection::global(cx).is_rtl() {
            line.origin.x -= out;
        }
        Some(reorder::Landing { moved, after, line })
    }

    fn hover(&self, ix: usize, inside: bool, cx: &mut App) {
        let id = &self.rows[ix].id;
        self.state.update(cx, |state, cx| {
            if (state.hovered.as_ref() == Some(id)) != inside {
                state.hovered = inside.then(|| id.clone());
                cx.notify();
            }
        });
    }

    fn caret(
        self: &Rc<Self>,
        ix: usize,
        item: &SidebarMenuItem,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let row = &self.rows[ix];
        let label = item
            .details
            .as_deref()
            .and_then(|d| d.disclosure.clone())
            .unwrap_or_else(|| item.label.clone());
        let open = row.expansion == Some(true);
        let icon = if open {
            IconName::ChevronDown
        } else if LayoutDirection::global(cx).is_rtl() {
            IconName::ChevronLeft
        } else {
            IconName::ChevronRight
        };
        let owner = self.clone();
        div()
            .id("chevron")
            .role(Role::Button)
            .aria_label(label)
            .aria_expanded(open)
            .flex_none()
            .child(Icon::new(icon).xsmall())
            .when(!row.disabled, |arrow| {
                arrow.on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    owner.remember(ix, cx);
                    owner.focus.focus(window, cx);
                    owner.disclose(ix, !open, window, cx);
                })
            })
    }

    fn words(item: &SidebarMenuItem, window: &mut Window, cx: &mut App) -> gpui::Div {
        let details = item.details.as_deref();
        let contents = details.and_then(|d| d.label.as_ref()).map_or_else(
            || item.label.clone().into_any_element(),
            |draw| draw(window, cx),
        );
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .child(
                div()
                    .min_w_0()
                    .w_full()
                    .truncate()
                    .refine_style(&item.label_style)
                    .child(contents),
            )
            .when_some(
                details.and_then(|d| d.description.clone()),
                |column, description| {
                    column.child(
                        div()
                            .flex_row_dir(cx)
                            .min_w_0()
                            .items_center()
                            .gap_by(Space::Hair)
                            .ps(details.map_or(px(0.), |d| d.inset), cx)
                            .step(Step::Small)
                            .text_color(cx.theme().muted())
                            .children(details.and_then(|d| d.sign.clone()))
                            .child(div().flex_1().min_w_0().truncate().child(description)),
                    )
                },
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{button::Button, sidebar::SidebarItem as _, test::TestWindowExt as _};
    use gpui::{Context, ListAlignment, Render, TestAppContext};

    struct Outline {
        rows: SidebarRows,
        scroll: ListState,
        drawn: Rc<Cell<usize>>,
        opened: Rc<Cell<Option<usize>>>,
        activated: Rc<Cell<Option<usize>>>,
    }

    impl Render for Outline {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (drawn, opened, activated) = (
                self.drawn.clone(),
                self.opened.clone(),
                self.activated.clone(),
            );
            let tree = SidebarMenu::from_rows(self.rows.clone(), move |ix, _, _| {
                drawn.set(drawn.get() + 1);
                let opened = opened.clone();
                let activated = activated.clone();
                SidebarMenuItem::new(format!("Row {ix}"))
                    .context_menu(move |menu, _, _| {
                        opened.set(Some(ix));
                        menu.label("Commands")
                    })
                    .on_click(move |_, _, _| activated.set(Some(ix)))
            })
            .track_scroll(&self.scroll)
            .size_full();
            div()
                .size_full()
                .flex()
                .child(tree.render("outline", window, cx))
        }
    }

    struct ActionRow;

    impl Render for ActionRow {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let rows = [SidebarRow::new("entry", 0)].into_iter().collect();
            let tree = SidebarMenu::from_rows(rows, |_, _, _| {
                SidebarMenuItem::new("Entry")
                    .tooltip("Details")
                    .actions(|_, _| div().debug_selector(|| "row-action".into()).child("Edit"))
            });
            div().size_full().child(tree.render("outline", window, cx))
        }
    }

    #[gpui::test]
    fn actions_and_tooltip_share_the_row_hover(cx: &mut TestAppContext) {
        let (_, mut window) = crate::test::open(cx, |_, _| ActionRow);
        window.simulate_resize(gpui::size(px(280.), px(180.)));
        window.run_until_parked();
        let row = window.debug_bounds("entry").expect("row");
        window.simulate_mouse_move(row.center(), None, Modifiers::none());
        window.run_until_parked();
        assert!(window.debug_bounds("row-action").is_some());
        assert!(window.debug_bounds("tip").is_some());
        window.simulate_mouse_move(gpui::point(px(20.), px(160.)), None, Modifiers::none());
        window.run_until_parked();
        assert!(window.debug_bounds("row-action").is_none());
        assert!(window.debug_bounds("tip").is_none());
    }

    /// A row with a button that is always there, beside one that comes with the pointer. Both keep their
    /// presses from the row, so a press let go elsewhere never opens it.
    #[derive(Default)]
    struct AddRow {
        added: Rc<Cell<usize>>,
        opened: Rc<Cell<usize>>,
    }

    impl Render for AddRow {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (added, opened) = (self.added.clone(), self.opened.clone());
            let rows = [SidebarRow::new("entry", 0)].into_iter().collect();
            let tree = SidebarMenu::from_rows(rows, move |_, _, _| {
                let buttons = |more: bool| {
                    let added = added.clone();
                    move |_: &mut Window, _: &mut App| {
                        let added = added.clone();
                        div()
                            .flex()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .when(more, |buttons| {
                                buttons
                                    .child(Button::new("more").label("More").on_click(|_, _, _| {}))
                            })
                            .child(Button::new("add").label("Add").on_click(move |_, _, cx| {
                                cx.stop_propagation();
                                added.set(added.get() + 1);
                            }))
                    }
                };
                let opened = opened.clone();
                SidebarMenuItem::new("Entry")
                    .suffix(buttons(false))
                    .actions(buttons(true))
                    .on_click(move |_, _, _| opened.set(opened.get() + 1))
            });
            div().size_full().child(tree.render("outline", window, cx))
        }
    }

    #[gpui::test]
    fn a_press_before_the_first_hover_stays_with_its_button(cx: &mut TestAppContext) {
        let left = MouseButton::Left;
        for (let_go_on_it, expected) in [(true, (1, 0)), (false, (0, 0))] {
            let row = AddRow::default();
            let (added, opened) = (row.added.clone(), row.opened.clone());
            let (_, mut window) = crate::test::open(cx, move |_, _| row);
            window.simulate_resize(size(px(280.), px(180.)));
            window.simulate_mouse_move(point(px(20.), px(160.)), None, Modifiers::none());
            window.run_until_parked();
            assert!(window.debug_bounds("more").is_none());
            let add = window.debug_bounds("add").expect("the button at rest");
            let entry = window.debug_bounds("entry").expect("row");
            let words = point(entry.left() + px(30.), entry.center().y);

            // The pointer comes with the press, so the actions come between it and the release.
            window.simulate_mouse_down(add.center(), left, Modifiers::none());
            window.run_until_parked();
            assert!(window.debug_bounds("more").is_some());
            assert_eq!(window.debug_bounds("add"), Some(add));
            let end = if let_go_on_it { add.center() } else { words };
            window.simulate_mouse_move(end, left, Modifiers::none());
            window.simulate_mouse_up(end, left, Modifiers::none());
            window.run_until_parked();
            assert_eq!((added.get(), opened.get()), expected);

            // The rest of the row still opens it.
            window.simulate_click(words, Modifiers::none());
            window.run_until_parked();
            assert_eq!((added.get(), opened.get()), (expected.0, 1));
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    enum Hit {
        Add,
        Open,
        Select(SidebarSelect),
    }

    /// The app supplies ordinary buttons, with no propagation handlers. The count and the
    /// button next to it stay in place when a second button appears.
    #[derive(Default)]
    struct CountedRow(Rc<RefCell<Vec<Hit>>>);

    impl Render for CountedRow {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let rows = [SidebarRow::new("entry", 0).selectable(true)]
                .into_iter()
                .collect();
            let (hits, selected) = (self.0.clone(), self.0.clone());
            let tree = SidebarMenu::from_rows(rows, move |_, _, _| {
                let slot = |more: bool| {
                    let hits = hits.clone();
                    move |_: &mut Window, _: &mut App| {
                        let added = hits.clone();
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .when(more, |slot| slot.child(Button::new("more").label("More")))
                            .child(div().debug_selector(|| "count".into()).child("12"))
                            .child(Button::new("add").label("Add").on_click(move |_, _, _| {
                                added.borrow_mut().push(Hit::Add);
                            }))
                    }
                };
                let opened = hits.clone();
                SidebarMenuItem::new("Entry")
                    .suffix(slot(false))
                    .actions(slot(true))
                    .on_click(move |_, _, _| opened.borrow_mut().push(Hit::Open))
            })
            .on_select(move |request, _, _| {
                selected.borrow_mut().push(Hit::Select(request.clone()));
            });
            div().size_full().child(tree.render("outline", window, cx))
        }
    }

    #[gpui::test]
    fn an_add_button_neither_opens_nor_selects_its_row(cx: &mut TestAppContext) {
        let secondary = cx.update(|cx| Modifiers::secondary_key(cx));
        for modifiers in [Modifiers::none(), secondary, Modifiers::shift()] {
            let row = CountedRow::default();
            let hits = row.0.clone();
            let (_, mut window) = crate::test::open(cx, move |_, _| row);
            window.simulate_resize(size(px(320.), px(180.)));
            window.simulate_mouse_move(point(px(20.), px(160.)), None, modifiers);
            window.run_until_parked();
            let add = window.debug_bounds("add").expect("button at rest").center();
            let words = window.debug_bounds("entry").expect("row").left() + px(20.);
            assert!(window.debug_bounds("more").is_none());

            // The first press arrives with the pointer. The next two start in the actions.
            for end in [add, add, point(words, add.y)] {
                window.simulate_mouse_down(add, MouseButton::Left, modifiers);
                window.run_until_parked();
                assert!(window.debug_bounds("more").is_some());
                assert_eq!(window.debug_bounds("add").expect("button").center(), add);
                window.simulate_mouse_move(end, MouseButton::Left, modifiers);
                window.simulate_mouse_up(end, MouseButton::Left, modifiers);
                window.run_until_parked();
                if end == add {
                    assert_eq!(hits.take(), [Hit::Add], "{modifiers:?}");
                    window.update(|window, _| {
                        assert_eq!(window.find("add").focused(), Some(true));
                    });
                } else {
                    assert!(hits.borrow().is_empty(), "{modifiers:?}");
                }
            }
        }
    }

    #[gpui::test]
    fn the_count_and_the_gap_still_belong_to_the_row(cx: &mut TestAppContext) {
        let row = CountedRow::default();
        let hits = row.0.clone();
        let (_, mut window) = crate::test::open(cx, move |_, _| row);
        window.simulate_resize(size(px(320.), px(180.)));
        window.simulate_mouse_move(point(px(20.), px(160.)), None, Modifiers::none());
        window.run_until_parked();
        let count = window
            .debug_bounds("count")
            .expect("count at rest")
            .center();
        window.simulate_mouse_down(count, MouseButton::Left, Modifiers::none());
        window.run_until_parked();
        window.simulate_mouse_up(count, MouseButton::Left, Modifiers::none());
        window.run_until_parked();
        assert_eq!(hits.take(), [Hit::Open]);

        let count = window.debug_bounds("count").expect("count in the actions");
        let add = window.debug_bounds("add").expect("button in the actions");
        assert!(count.right() < add.left());
        let gap = point((count.right() + add.left()) / 2., count.center().y);
        let secondary = cx.update(|cx| Modifiers::secondary_key(cx));
        window.simulate_click(gap, secondary);
        window.run_until_parked();
        assert_eq!(
            hits.take(),
            [Hit::Select(SidebarSelect::Toggle("entry".into()))]
        );
        window.simulate_click(count.center(), Modifiers::shift());
        window.run_until_parked();
        assert_eq!(
            hits.take(),
            [Hit::Select(SidebarSelect::Range {
                to: "entry".into(),
                add: false,
            })]
        );
    }

    #[gpui::test]
    fn an_activated_row_survives_a_smaller_viewport(cx: &mut TestAppContext) {
        struct Resizing {
            scroll: ListState,
            small: bool,
            border: Pixels,
        }
        impl Render for Resizing {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let rows = (0..10)
                    .map(|i| SidebarRow::new(("row", i as usize), 0))
                    .collect();
                let border = self.border;
                let owner = cx.weak_entity();
                let menu = SidebarMenu::from_rows(rows, move |i, _, _| {
                    let owner = owner.clone();
                    SidebarMenuItem::new(format!("Row {i}"))
                        .border(border)
                        .on_click(move |_, _, cx| {
                            _ = owner.update(cx, |view, cx| {
                                view.small = true;
                                cx.notify();
                            });
                        })
                })
                .track_scroll(&self.scroll)
                .size_full();
                div()
                    .flex()
                    .w(px(280.))
                    .h(px(if self.small { 80. } else { 200. }))
                    .child(menu.render("resizing", window, cx))
            }
        }
        // Cover both the unmounted target and a partially visible row whose
        // border lies outside the padding box.
        for (id, border) in [("row-4", px(0.)), ("row-2", px(1.)), ("row-2", px(2.))] {
            let (view, mut window) = crate::test::open(cx, move |_, _| Resizing {
                border,
                scroll: ListState::new(0, ListAlignment::Top, px(24.)),
                small: false,
            });
            window.simulate_resize(gpui::size(px(300.), px(260.)));
            window.run_until_parked();
            let row = window.debug_bounds(id).expect("row before activation");
            if id == "row-4" {
                assert!(row.top() > px(80.));
            } else {
                assert!(row.top() < px(80.) && row.bottom() > px(80.));
            }
            window.simulate_click(row.center(), Modifiers::none());
            window.run_until_parked();
            assert!(view.read_with(&window, |view, _| view.small));
            window.update(|window, _| {
                assert_eq!(window.find("resizing").focused(), Some(true));
            });
            let row = window.debug_bounds(id).expect("activated row");
            assert!(row.top() >= px(0.) && row.bottom() <= px(80.), "{row:?}");
        }
    }

    #[gpui::test]
    fn the_tree_keeps_one_focus_and_builds_the_destination_of_a_long_jump(cx: &mut TestAppContext) {
        let (outline, mut window) = crate::test::open(cx, |_, _| Outline {
            rows: (0..2000)
                .map(|ix| SidebarRow::new(("row", ix as usize), 0).disabled(ix == 1999))
                .collect(),
            scroll: ListState::new(0, ListAlignment::Top, px(24.)),
            drawn: Rc::default(),
            opened: Rc::default(),
            activated: Rc::default(),
        });
        window.simulate_resize(gpui::size(px(280.), px(180.)));
        window.run_until_parked();
        outline.read_with(&window, |outline, _| outline.drawn.set(0));
        for key in ["tab", "end", "shift-f10", "escape", "enter"] {
            window.update(|window, cx| window.press(key, cx));
            window.run_until_parked();
        }
        outline.read_with(&window, |outline, _| {
            assert_eq!(outline.opened.get(), Some(1998));
            assert_eq!(outline.activated.get(), Some(1998));
            assert!(outline.scroll.bounds_for_item(1998).is_some());
            assert!(outline.drawn.get() < 2000);
        });
    }
}
