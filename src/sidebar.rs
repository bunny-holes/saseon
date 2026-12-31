//! A sidebar: an app's places down one side of its window, in groups and menus, folding to their icons.
//!
//! ```
//! use saseon::IntoElement;
//! use saseon::IconName;
//! use saseon::sidebar::{Sidebar, SidebarGroup, SidebarMenu, SidebarMenuItem};
//!
//! # fn view(collapsed: bool) -> impl IntoElement {
//! Sidebar::new("places").collapsed(collapsed).child(
//!     SidebarGroup::new("Library").child(
//!         SidebarMenu::new()
//!             .child(SidebarMenuItem::new("Inbox").icon(IconName::Inbox).active(true))
//!             .child(SidebarMenuItem::new("Starred").icon(IconName::Star)),
//!     ),
//! )
//! # }
//! ```

mod menu;
mod reorder;

pub use menu::{SidebarRow, SidebarRows, SidebarSelect};

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px, svg,
};
use gpui_base::{LayoutDirection, LogicalStyledExt as _, StyledExt as _};

use crate::button::{Button, ButtonVariants as _};
use crate::draw::{Chamfer, Fade, Outline, ROW_HOVER, chosen_plate, focus_visible, hover_plate};
use crate::icon::{Icon, IconName};
use crate::scroll::ScrollableElement as _;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Theme, Tone, making, turned};
use crate::tooltip::{Placement, with_tooltip};
use crate::{Collapsible, Selectable, Side, Sizable as _};

/// A sidebar's width when nothing else is given.
const DEFAULT_WIDTH: Pixels = px(255.);

/// The width of a [`Sidebar`] folded to its icons ([`SidebarCollapsible::Icon`]). The sidebar takes it over the width
/// it was given, so a layout that needs it before the sidebar is laid out, such as a window's least size, reads it here.
pub const COLLAPSED_WIDTH: Pixels = px(48.);

/// A menu row's height.
const ROW: f32 = 28.;

/// The side of a row's icon.
const ICON: f32 = 16.;

/// What a press on a row does.
type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// What a builder of a part beside a label draws.
type Suffix = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// How a [`Sidebar`] folds when it is collapsed, as GPUI Kit has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapsible {
    /// Folded to its icons, [`COLLAPSED_WIDTH`] wide.
    #[default]
    Icon,
    /// Gone from the window, its width given back to the layout.
    Offcanvas,
    /// Never folded: it ignores [`Sidebar::collapsed`].
    None,
}

/// `true` folds it to its icons, `false` never folds it.
impl From<bool> for SidebarCollapsible {
    fn from(collapsible: bool) -> Self {
        if collapsible { Self::Icon } else { Self::None }
    }
}

/// What a [`Sidebar`] holds: a [`SidebarGroup`] or a [`SidebarMenu`], told whether it is folded to its icons.
pub trait SidebarItem: Collapsible + Clone {
    /// Draws it under `id`, which keeps the state of its rows (a submenu open, the keyboard focus) apart from the
    /// others'.
    fn render(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement;
}

/// The keyboard focus handles of a sidebar's rows, in their order, so Up and Down go from one row to the next.
#[derive(Default)]
struct Rows(RefCell<Vec<FocusHandle>>);

/// The first child is the row, including its border and excluding any submenu.
/// A canvas inside the button would measure only its padding box.
fn measure_row(
    container: gpui::Div,
    measure: impl Fn(gpui::Bounds<Pixels>, &mut Window, &mut App) + 'static,
) -> gpui::Div {
    container.on_children_prepainted(move |children, window, cx| {
        if let Some(&bounds) = children.first() {
            measure(bounds, window, cx);
        }
    })
}

thread_local! {
    /// The rows of the sidebar being drawn, which the menus drawn in it join.
    static DRAWING: RefCell<Option<Rc<Rows>>> = const { RefCell::new(None) };
}

/// The physical edge a sidebar on `side` stands against: [`Side::Left`] is the start, so the right when the layout runs
/// right to left.
fn physical_side(side: Side, cx: &App) -> Side {
    match (side, LayoutDirection::global(cx)) {
        (Side::Left, LayoutDirection::Rtl) => Side::Right,
        (Side::Right, LayoutDirection::Rtl) => Side::Left,
        (side, _) => side,
    }
}

/// GPUI Kit's `Sidebar`: a column on the panel, ruled in hair on the side toward the content, with a header, its groups
/// and menus in a scroll area, and a footer. Collapsed, it folds to its icons ([`COLLAPSED_WIDTH`] wide, each row's name
/// in a tooltip) or leaves the window, as [`Self::collapsible`] says; it folds in one frame. Each enabled row is a stop
/// in the Tab order, and Up, Down, Home and End go along the rows of every menu in it.
#[derive(IntoElement)]
pub struct Sidebar<E: SidebarItem + 'static> {
    id: ElementId,
    style: StyleRefinement,
    content: Vec<E>,
    scroll: Option<gpui::ListState>,
    reveal: Option<usize>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    side: Side,
    collapsible: SidebarCollapsible,
    collapsed: bool,
}

impl<E: SidebarItem> Sidebar<E> {
    /// An empty sidebar at the start of the window, 255 pixels wide unless its style says otherwise.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            content: Vec::new(),
            scroll: None,
            reveal: None,
            header: None,
            footer: None,
            side: Side::Left,
            collapsible: SidebarCollapsible::Icon,
            collapsed: false,
        }
    }

    /// Retain the scroll position in the host while this sidebar is hidden.
    /// Each top-level group or menu is a virtual list item.
    #[must_use]
    pub fn track_scroll(mut self, state: &gpui::ListState) -> Self {
        self.scroll = Some(state.clone());
        self
    }

    /// Reveal a top-level group when the requested index changes. Manual scrolling
    /// is preserved across unrelated redraws.
    #[must_use]
    pub fn reveal_item(mut self, index: usize) -> Self {
        self.reveal = Some(index);
        self
    }

    /// The side of the window it stands at: [`Side::Left`], the start, unless told.
    #[must_use]
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// How it folds when collapsed: `true` is [`SidebarCollapsible::Icon`], `false` [`SidebarCollapsible::None`].
    #[must_use]
    pub fn collapsible(mut self, collapsible: impl Into<SidebarCollapsible>) -> Self {
        self.collapsible = collapsible.into();
        self
    }

    /// Whether it is folded.
    #[must_use]
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// What stands at its top, over the scroll area: the app's name, a switcher.
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// What stands at its foot, under the scroll area: the person signed in.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Put `child` after the groups and menus it has.
    #[must_use]
    pub fn child(mut self, child: E) -> Self {
        self.content.push(child);
        self
    }

    /// Put `children` after the groups and menus it has.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = E>) -> Self {
        self.content.extend(children);
        self
    }
}

impl<E: SidebarItem> Styled for Sidebar<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<E: SidebarItem> RenderOnce for Sidebar<E> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let folded = self.collapsed && self.collapsible != SidebarCollapsible::None;
        if folded && self.collapsible == SidebarCollapsible::Offcanvas {
            return div().id(self.id).into_any_element();
        }
        let icons = folded;
        let pad = if icons { Space::Near } else { Space::Gap };
        let content = if self.scroll.is_some() || self.reveal.is_some() {
            groups(
                self.content,
                self.scroll,
                &self.id,
                self.reveal,
                icons,
                window,
                cx,
            )
        } else {
            let rows = window
                .use_keyed_state(
                    SharedString::from(format!("{}-rows", self.id)),
                    cx,
                    |_, _| Rc::new(Rows::default()),
                )
                .read(cx)
                .clone();
            rows.0.borrow_mut().clear();
            let outer = DRAWING.replace(Some(rows));
            let id = self.id.clone();
            let content: Vec<AnyElement> = self
                .content
                .into_iter()
                .enumerate()
                .map(|(ix, item)| {
                    item.collapsed(icons)
                        .render(SharedString::from(format!("{id}-{ix}")), window, cx)
                        .into_any_element()
                })
                .collect();
            DRAWING.set(outer);
            div()
                .id("content")
                .flex_1()
                .min_h_0()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_by(Space::Gap)
                        .pad(pad)
                        .children(content),
                )
                .overflow_y_scrollbar()
                .into_any_element()
        };
        let side = physical_side(self.side, cx);
        div()
            .id(self.id)
            .role(Role::Navigation)
            .flex()
            .flex_col()
            .flex_none()
            .h_full()
            .overflow_hidden()
            .relative()
            .fill(Fill::Panel, &theme)
            .rule(
                if side == Side::Left {
                    crate::styled::Side::Right
                } else {
                    crate::styled::Side::Left
                },
                Tone::Hair,
                &theme,
            )
            .w(DEFAULT_WIDTH)
            .refine_style(&self.style)
            .when(icons, |sidebar| sidebar.w(COLLAPSED_WIDTH))
            .when_some(self.header, |sidebar, header| {
                sidebar.child(
                    div()
                        .id("header")
                        .flex_row_dir(cx)
                        .items_center()
                        .gap_by(Space::Near)
                        .pad_x(pad)
                        .pt(unit(pad.px()))
                        .child(header),
                )
            })
            .child(content)
            .when_some(self.footer, |sidebar, footer| {
                sidebar.child(
                    div()
                        .id("footer")
                        .flex_row_dir(cx)
                        .items_center()
                        .gap_by(Space::Near)
                        .pad_x(pad)
                        .pb(unit(pad.px()))
                        .child(footer),
                )
            })
            .into_any_element()
    }
}

/// Render groups on demand and leave their measured heights with the list owner.
fn groups<E: SidebarItem + 'static>(
    content: Vec<E>,
    scroll: Option<gpui::ListState>,
    id: &ElementId,
    reveal: Option<usize>,
    icons: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let len = content.len();
    let state = scroll.unwrap_or_else(|| {
        window
            .use_keyed_state((id.clone(), "groups"), cx, |_, _| {
                gpui::ListState::new(len, gpui::ListAlignment::Top, px(120.))
            })
            .read(cx)
            .clone()
    });
    menu::resize(&state, len);
    let previous = window.use_keyed_state((id.clone(), "reveal"), cx, |_, _| {
        std::cell::Cell::new(None)
    });
    let request = reveal.filter(|&index| index < len);
    if previous.read(cx).replace(request) != request
        && let Some(index) = request
    {
        state.scroll_to_reveal_item(index);
    }
    let pad = if icons { Space::Near } else { Space::Gap };
    let key = Arc::new(id.clone());
    let list = gpui::list(state.clone(), move |ix, window, cx| {
        let id = ElementId::NamedChild(key.clone(), ix.to_string().into());
        let item = content[ix].clone().collapsed(icons).render(id, window, cx);
        div()
            .w_full()
            .pad_x(pad)
            .pb(unit(pad.px()))
            .when(ix == 0, |row| row.pt(unit(pad.px())))
            .child(item)
            .into_any_element()
    })
    .size_full();
    div()
        .id("content")
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .child(list)
        .vertical_scrollbar(&state)
        .into_any_element()
}

/// GPUI Kit's `SidebarToggleButton`: a small ghost button with the side bar's icon that folds a [`Sidebar`] and opens it
/// again, telling assistive technology whether it is open.
#[derive(IntoElement)]
pub struct SidebarToggleButton {
    id: ElementId,
    collapsed: bool,
    accessibility_label: SharedString,
    on_click: Option<OnClick>,
}

impl SidebarToggleButton {
    /// A button named "Toggle sidebar" for a sidebar that is open.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: "collapse".into(),
            collapsed: false,
            accessibility_label: "Toggle sidebar".into(),
            on_click: None,
        }
    }

    /// The side of its sidebar. Its icon is the same on either side.
    #[must_use]
    pub fn side(self, _side: Side) -> Self {
        self
    }

    /// Whether its sidebar is folded.
    #[must_use]
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Its name, and its tooltip, in place of "Toggle sidebar".
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = label.into();
        self
    }

    /// What a press does: the app folds the sidebar or opens it.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Default for SidebarToggleButton {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for SidebarToggleButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let button = Button::icon_only(self.id, IconName::PanelLeft, self.accessibility_label)
            .ghost()
            .small()
            .aria_expanded(!self.collapsed);
        match self.on_click {
            Some(on_click) => button.on_click(move |event, window, cx| on_click(event, window, cx)),
            None => button,
        }
    }
}

/// GPUI Kit's `SidebarGroup`: a small muted label over the menus or groups it holds; folded, the label goes. A screen
/// reader reads it as a group named by its label.
#[derive(Clone)]
pub struct SidebarGroup<E: SidebarItem + 'static> {
    label: SharedString,
    suffix: Option<Suffix>,
    collapsed: bool,
    children: Vec<E>,
}

impl<E: SidebarItem> SidebarGroup<E> {
    /// An empty group under `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            suffix: None,
            collapsed: false,
            children: Vec::new(),
        }
    }

    /// A part at the end of its label, such as a button that adds to it.
    #[must_use]
    pub fn suffix<F, S>(mut self, builder: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> S + 'static,
        S: IntoElement,
    {
        self.suffix = Some(Rc::new(move |window, cx| {
            builder(window, cx).into_any_element()
        }));
        self
    }

    /// Put `child` after the ones it has.
    #[must_use]
    pub fn child(mut self, child: E) -> Self {
        self.children.push(child);
        self
    }

    /// Put `children` after the ones it has.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = E>) -> Self {
        self.children.extend(children);
        self
    }
}

impl<E: SidebarItem> Collapsible for SidebarGroup<E> {
    fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    fn is_collapsed(&self) -> bool {
        self.collapsed
    }
}

impl<E: SidebarItem> SidebarItem for SidebarGroup<E> {
    fn render(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let id = id.into();
        let theme = *cx.theme();
        let suffix = self.suffix.map(|suffix| suffix(window, cx));
        let children: Vec<AnyElement> = self
            .children
            .into_iter()
            .enumerate()
            .map(|(ix, child)| {
                child
                    .collapsed(self.collapsed)
                    .render(SharedString::from(format!("{id}-{ix}")), window, cx)
                    .into_any_element()
            })
            .collect();
        div()
            .id(id)
            .role(Role::Group)
            .aria_label(self.label.clone())
            .flex()
            .flex_col()
            .when(!self.collapsed, |group| {
                group.child(
                    div()
                        .flex_row_dir(cx)
                        .flex_none()
                        .items_center()
                        .justify_between()
                        .gap_by(Space::Near)
                        .h(unit(ROW))
                        .px(unit(8.))
                        .step(Step::Small)
                        .tone(Tone::Muted, &theme)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(self.label),
                        )
                        .children(suffix),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_by(Space::Hair)
                    .children(children),
            )
    }
}

/// GPUI Kit's `SidebarMenu`: rows one under another, read by a screen reader as a list.
#[derive(Clone, Default)]
pub struct SidebarMenu {
    source: Option<menu::Source>,
    select: Option<menu::Select>,
    selecting: bool,
    scroll: Option<gpui::ListState>,
    name: Option<SharedString>,
    focus: Option<FocusHandle>,
    style: StyleRefinement,
    collapsed: bool,
    items: Vec<SidebarMenuItem>,
}

impl Styled for SidebarMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl SidebarMenu {
    /// Name this group of rows for assistive technology.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// A focus target for entering the menu with the keyboard. When focused,
    /// Down enters the first enabled row and Up enters the last.
    #[must_use]
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// A menu of no rows.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Put `child` after the rows it has.
    #[must_use]
    pub fn child(mut self, child: impl Into<SidebarMenuItem>) -> Self {
        self.items.push(child.into());
        self
    }

    /// Put `children` after the rows it has.
    #[must_use]
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<SidebarMenuItem>>,
    ) -> Self {
        self.items.extend(children.into_iter().map(Into::into));
        self
    }
}

impl Collapsible for SidebarMenu {
    fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    fn is_collapsed(&self) -> bool {
        self.collapsed
    }
}

impl SidebarItem for SidebarMenu {
    fn render(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let id = id.into();
        if self.source.is_some()
            || self.focus.is_some()
            || self.select.is_some()
            || self.scroll.is_some()
            || self.items.iter().any(|item| item.details.is_some())
        {
            return self.render_tree(id, window, cx);
        }
        let rows = DRAWING.with_borrow(Clone::clone).unwrap_or_default();
        let items: Vec<AnyElement> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(ix, item)| {
                let item_id = item
                    .id
                    .clone()
                    .unwrap_or_else(|| SharedString::from(format!("{id}-{ix}")).into());
                item.collapsed(self.collapsed)
                    .draw(item_id, Some(&rows), window, cx)
            })
            .collect();
        div()
            .id(id)
            .role(Role::List)
            .when_some(self.name, gpui::StatefulInteractiveElement::aria_label)
            .flex()
            .flex_col()
            .gap_by(Space::Hair)
            .refine_style(&self.style)
            .children(items)
            .into_any_element()
    }
}

/// GPUI Kit's `SidebarMenuItem`: a row with an icon, its label and a part at its end, ink on the panel, a step off it
/// under the pointer; the active row turns over, a plate cut at its top right. A row with children opens a
/// submenu under it with an optional [guide](Self::submenu_guide): a press on its chevron, or Right and Left, opens and closes it. Folded,
/// the row is its icon alone and its label a tooltip. It is a button to a screen reader, selected when active.
#[derive(Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one of Kit's builder flags"
)]
pub struct SidebarMenuItem {
    details: Option<Box<menu::Details>>,
    id: Option<ElementId>,
    label: SharedString,
    tooltip: Option<SharedString>,
    icon: Option<Icon>,
    accessibility_label: Option<SharedString>,
    active: bool,
    disabled: bool,
    collapsed: bool,
    submenu_guide: bool,
    default_open: bool,
    request_open: bool,
    reveal: Option<Rc<std::cell::Cell<bool>>>,
    click_to_open: bool,
    click_to_toggle: bool,
    on_click: Option<OnClick>,
    suffix: Option<Suffix>,
    children: Vec<SidebarMenuItem>,
    style: StyleRefinement,
    label_style: StyleRefinement,
    context_menu: Option<MenuBuilder>,
}

type MenuBuilder = crate::menu::context_menu::Builder;

impl SidebarMenuItem {
    /// A tooltip in both layouts, for a label the menu may have shortened.
    #[must_use]
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// A row named `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            details: None,
            label: label.into(),
            tooltip: None,
            icon: None,
            accessibility_label: None,
            active: false,
            disabled: false,
            collapsed: false,
            submenu_guide: true,
            default_open: false,
            request_open: false,
            reveal: None,
            click_to_open: false,
            click_to_toggle: false,
            on_click: None,
            suffix: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
            label_style: StyleRefinement::default(),
            context_menu: None,
        }
    }

    /// Refines its label, after its own look, as GPUI Kit's.
    #[must_use]
    pub fn label_style(mut self, style: StyleRefinement) -> Self {
        self.label_style = style;
        self
    }

    /// Opens the menu `f` makes on a press of the right button on the row, as GPUI Kit's.
    #[must_use]
    pub fn context_menu(
        mut self,
        f: impl Fn(
            crate::menu::PopupMenu,
            &mut Window,
            &mut gpui::Context<crate::menu::PopupMenu>,
        ) -> crate::menu::PopupMenu
        + 'static,
    ) -> Self {
        self.context_menu = Some(Rc::new(f));
        self
    }

    /// Its own id, in place of its place in its menu (`{menu}-{n}`, the menu's `{sidebar}-{n}`, from 0), so its focus
    /// and an open submenu stay with it when rows come before it. A test finds its row by it.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The icon before its label, and all of it when its sidebar is folded: an [`IconName`] or an [`Icon`], as GPUI
    /// Kit's takes.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// What a screen reader reads for it, in place of its label.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Whether it is the place the app shows.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Ask the enclosing list to show this menu row once, without taking
    /// focus. Set this when the requested row changes. For a virtualized
    /// sidebar, first bring its group into range with [`Sidebar::track_scroll`].
    #[must_use]
    pub fn request_reveal(mut self, reveal: bool) -> Self {
        self.reveal = reveal.then(|| Rc::new(std::cell::Cell::new(true)));
        self
    }

    /// What a press, Return or Space on it does.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Whether to draw the vertical line beside this row's children. Shown by default.
    /// Hiding it keeps the same indentation. Each submenu makes its own choice.
    #[must_use]
    pub fn submenu_guide(mut self, visible: bool) -> Self {
        self.submenu_guide = visible;
        self
    }

    /// Whether its submenu is open the first time it is drawn.
    #[must_use]
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Opens its submenu in this frame, as GPUI Kit's does: for an app that moves to the row's place by other means.
    /// The row is still closed by a press, Left, or its chevron.
    #[must_use]
    pub fn request_open(mut self, open: bool) -> Self {
        self.request_open = open;
        self
    }

    /// A press on the row opens its submenu, besides what [`Self::on_click`] does.
    #[must_use]
    pub fn click_to_open(mut self, click_to_open: bool) -> Self {
        self.click_to_open = click_to_open;
        self
    }

    /// A press on the row opens its submenu or closes it, besides what [`Self::on_click`] does.
    #[must_use]
    pub fn click_to_toggle(mut self, click_to_toggle: bool) -> Self {
        self.click_to_toggle = click_to_toggle;
        self
    }

    /// The rows of its submenu.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }

    /// A part at the end of its label: a count, a badge.
    #[must_use]
    pub fn suffix<F, E>(mut self, builder: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        self.suffix = Some(Rc::new(move |window, cx| {
            builder(window, cx).into_any_element()
        }));
        self
    }

    /// Dimmed, out of the Tab order and deaf.
    #[must_use]
    pub fn disable(mut self, disable: bool) -> Self {
        self.disabled = disable;
        self
    }

    /// Draws the row and, open, its submenu, its rows' handles joining `rows`.
    fn draw(
        self,
        id: ElementId,
        rows: Option<&Rc<Rows>>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let outer = *cx.theme();
        let outline = crate::styles::StyleSheet::current(cx).outline_selection == Some(true);
        let invert = self.active && !outline;
        let theme = if invert { outer.inverted() } else { outer };
        let has_submenu = !self.children.is_empty();
        let open_state = has_submenu.then(|| {
            window.use_keyed_state((id.clone(), SharedString::from("open")), cx, {
                let open = self.default_open;
                move |_, _| open
            })
        });
        if self.request_open
            && let Some(open_state) = &open_state
        {
            open_state.update(cx, |open, _| *open = true);
        }
        let open = !self.collapsed && open_state.as_ref().is_some_and(|open| *open.read(cx));
        let focus = window
            .use_keyed_state((id.clone(), SharedString::from("focus")), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone()
            .tab_stop(!self.disabled);
        if !self.disabled
            && let Some(rows) = rows
        {
            rows.0.borrow_mut().push(focus.clone());
        }
        let keyboard = focus_visible(&focus, window);
        let label = self.label.clone();
        let name = self.accessibility_label.clone().unwrap_or(label.clone());
        let suffix = (!self.collapsed)
            .then(|| {
                self.suffix
                    .as_ref()
                    .map(|suffix| making(invert, cx, |cx| suffix(window, cx)))
            })
            .flatten();
        let row = div()
            .id("sidebar-item")
            .debug_selector(|| id.to_string())
            .relative()
            .role(Role::Button)
            .aria_label(name)
            .aria_selected(self.active)
            .when(has_submenu && !self.collapsed, |row| {
                row.aria_expanded(open)
            })
            .flex_row_dir(cx)
            .items_center()
            .gap_by(Space::Near)
            .h(unit(ROW))
            .px(unit(8.))
            .when(self.collapsed, |row| row.justify_center().px_0())
            .step(Step::Body)
            .tone(Tone::Ink, &theme)
            .when(self.active, |row| {
                if outline {
                    row.child(Outline::current(cx, Chamfer::Key, true).plate(
                        Some(theme.panel2()),
                        Some(crate::draw::Border::Solid(theme.signal())),
                    ))
                } else {
                    row.child(chosen_plate(Chamfer::Key, 0., outer.plate()))
                }
            })
            .when(!self.active && !self.disabled, |row| {
                row.group(ROW_HOVER)
                    .child(hover_plate(Chamfer::Key, theme.panel2()))
            })
            .when_some(self.icon.clone(), |row, icon| {
                let color = if self.active {
                    theme.ink()
                } else {
                    theme.muted()
                };
                let image = match icon.source() {
                    Ok(bytes) => svg().data(bytes),
                    Err(path) => svg().path(path.clone()),
                };
                row.child(image.flex_none().size(unit(ICON)).text_color(color))
            })
            .when(!self.collapsed, |row| {
                row.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(label.clone())
                        .refine_style(&self.label_style),
                )
                .children(suffix)
                .when_some(open_state.clone(), |row, open_state| {
                    row.child(chevron(open, &open_state, self.disabled, &theme))
                })
            })
            .when(keyboard, |row| {
                let shape = Outline::current(cx, Chamfer::Key, true);
                row.child(shape.focus(outer.ring()))
            })
            .refine_style(&self.style)
            .when(!self.disabled, |row| {
                let on_click = self.on_click.clone();
                let open_state = open_state.clone();
                let keyed_open = open_state.clone();
                let (click_to_open, click_to_toggle) = (self.click_to_open, self.click_to_toggle);
                let rows = rows.cloned();
                let own = focus.clone();
                row.track_focus(&focus)
                    .cursor_pointer()
                    .on_click(move |event, window, cx| {
                        if let Some(open_state) = &open_state {
                            if click_to_open {
                                set_open(open_state, true, cx);
                            } else if click_to_toggle {
                                set_open(open_state, !*open_state.read(cx), cx);
                            }
                        }
                        if let Some(on_click) = &on_click {
                            on_click(event, window, cx);
                        }
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        go(event, &own, rows.as_ref(), keyed_open.as_ref(), window, cx);
                    })
            });
        let tip = self.tooltip.or_else(|| self.collapsed.then_some(label));
        let row = if let Some(tip) = tip {
            with_tooltip(
                row,
                (id.clone(), SharedString::from("tip")),
                tip,
                Placement::Right,
                keyboard,
                window,
                cx,
            )
        } else {
            row
        };
        let row = if self.disabled {
            crate::a11y::disabled(row.fade(Fade::Disabled)).into_any_element()
        } else if let Some(menu) = self.context_menu.clone() {
            use crate::menu::ContextMenuExt as _;
            // The menu goes into the row as its child, so a box as large as the row says where it is.
            let row = row.context_menu(move |popup, window, cx| menu(popup, window, cx));
            crate::a11y::brought_into_view(div().id("sidebar-item-box").child(row))
                .into_any_element()
        } else {
            crate::a11y::brought_into_view(row).into_any_element()
        };
        let submenu = open.then(|| {
            let children: Vec<AnyElement> = self
                .children
                .into_iter()
                .enumerate()
                .map(|(ix, child)| {
                    let child_id = child
                        .id
                        .clone()
                        .unwrap_or_else(|| SharedString::from(format!("{id}-{ix}")).into());
                    child.draw(child_id, rows, window, cx)
                })
                .collect();
            div()
                .id("submenu")
                .role(Role::List)
                .flex()
                .flex_col()
                .gap_by(Space::Hair)
                .ms(px(14.), cx)
                .ps(px(8.), cx)
                .border_s(px(1.), cx)
                .border_color(if self.submenu_guide {
                    outer.hair()
                } else {
                    gpui::transparent_black()
                })
                .children(children)
        });
        div()
            .when_some(self.reveal, |container, pending| {
                measure_row(container, move |bounds, window, _| {
                    if pending.replace(false) {
                        window.request_autoscroll(bounds);
                    }
                })
            })
            .id(id)
            .role(Role::ListItem)
            .w_full()
            .flex()
            .flex_col()
            .gap_by(Space::Hair)
            .child(turned(invert, row))
            .children(submenu)
            .into_any_element()
    }
}

/// `when` and `map` while it is built, as GPUI Kit's.
impl gpui::prelude::FluentBuilder for SidebarMenuItem {}

/// Its row's look, refined after its own, as GPUI Kit's.
impl Styled for SidebarMenuItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Collapsible for SidebarMenuItem {
    fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    fn is_collapsed(&self) -> bool {
        self.collapsed
    }
}

/// The chevron at the end of a row with a submenu, which opens it and closes it: right while closed, down while open.
fn chevron(
    open: bool,
    open_state: &Entity<bool>,
    disabled: bool,
    theme: &Theme,
) -> impl IntoElement {
    let open_state = open_state.clone();
    div()
        .id("chevron")
        .flex_none()
        .child(
            svg()
                .path(if open {
                    IconName::ChevronDown.path()
                } else {
                    IconName::ChevronRight.path()
                })
                .size(unit(14.))
                .text_color(theme.muted()),
        )
        .when(!disabled, |chevron| {
            chevron.on_click(move |_, _, cx| {
                cx.stop_propagation();
                set_open(&open_state, !*open_state.read(cx), cx);
            })
        })
}

/// Opens a submenu or closes it.
fn set_open(state: &Entity<bool>, open: bool, cx: &mut App) {
    state.update(cx, |state, cx| {
        if *state != open {
            *state = open;
            cx.notify();
        }
    });
}

/// The keys on a row: Up, Down, Home and End go along the sidebar's rows; Right opens a submenu and Left closes it
/// (the other way round when the layout runs right to left).
fn go(
    event: &KeyDownEvent,
    own: &FocusHandle,
    rows: Option<&Rc<Rows>>,
    open_state: Option<&Entity<bool>>,
    window: &mut Window,
    cx: &mut App,
) {
    if !own.is_focused(window) || event.keystroke.modifiers.modified() {
        return;
    }
    let rtl = LayoutDirection::global(cx).is_rtl();
    let key = event.keystroke.key.as_str();
    let (open_key, close_key) = if rtl {
        ("left", "right")
    } else {
        ("right", "left")
    };
    match key {
        "up" | "down" | "home" | "end" => {
            let Some(rows) = rows else {
                return;
            };
            let target = {
                let rows = rows.0.borrow();
                let at = rows.iter().position(|row| row == own);
                let to = match key {
                    "up" => at.unwrap_or(rows.len()).checked_sub(1),
                    "down" => Some(at.map_or(0, |at| at + 1)),
                    "home" => Some(0),
                    _ => rows.len().checked_sub(1),
                };
                to.and_then(|to| rows.get(to).cloned())
            };
            cx.stop_propagation();
            if let Some(target) = target {
                window.focus(&target, cx);
            }
        }
        _ if key == open_key || key == close_key => {
            if let Some(open_state) = open_state {
                cx.stop_propagation();
                set_open(open_state, key == open_key, cx);
            }
        }
        _ => {}
    }
}

/// GPUI Kit's `SidebarHeader`: a row at a sidebar's top, a step off the panel under the pointer and while selected, such
/// as the app's name with a switcher.
#[derive(IntoElement)]
pub struct SidebarHeader {
    style: StyleRefinement,
    selector: Option<String>,
    selected: bool,
    children: Vec<AnyElement>,
}

/// GPUI Kit's `SidebarFooter`: the same row at a sidebar's foot, such as the person signed in.
#[derive(IntoElement)]
pub struct SidebarFooter {
    style: StyleRefinement,
    selector: Option<String>,
    selected: bool,
    children: Vec<AnyElement>,
}

/// The row of a [`SidebarHeader`] and a [`SidebarFooter`].
fn edge_row(
    id: &'static str,
    selector: Option<String>,
    style: &StyleRefinement,
    selected: bool,
    children: Vec<AnyElement>,
    cx: &App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    div()
        .id(id)
        .when_some(selector, |row, selector| {
            row.debug_selector(move || selector)
        })
        .flex_row_dir(cx)
        .flex_1()
        .min_w_0()
        .items_center()
        .gap_by(Space::Near)
        .p(unit(8.))
        .step(Step::Body)
        .tone(Tone::Ink, &theme)
        .relative()
        .when_else(
            selected,
            |row| row.child(chosen_plate(Chamfer::Key, 0., theme.panel2())),
            |row| {
                row.group(ROW_HOVER)
                    .child(hover_plate(Chamfer::Key, theme.panel2()))
            },
        )
        // The style is the content's, inside the row's room, as GPUI Kit's header and footer take it: a height given
        // is the content's, and the row keeps its padding round it.
        .child(
            div()
                .flex_row_dir(cx)
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_by(Space::Near)
                .refine_style(style)
                .children(children),
        )
}

macro_rules! edge {
    ($name:ident, $id:literal) => {
        impl $name {
            /// An empty row.
            #[must_use]
            pub fn new() -> Self {
                Self {
                    style: StyleRefinement::default(),
                    selector: None,
                    selected: false,
                    children: Vec::new(),
                }
            }

            /// The name a test finds it by, as GPUI's `debug_selector`.
            #[must_use]
            pub fn debug_selector(mut self, selector: impl FnOnce() -> String) -> Self {
                self.selector = Some(selector());
                self
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        /// Selected while what it opens is open.
        impl Selectable for $name {
            fn selected(mut self, selected: bool) -> Self {
                self.selected = selected;
                self
            }

            fn is_selected(&self) -> bool {
                self.selected
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                edge_row(
                    $id,
                    self.selector,
                    &self.style,
                    self.selected,
                    self.children,
                    cx,
                )
            }
        }
    };
}

edge!(SidebarHeader, "sidebar-header");
edge!(SidebarFooter, "sidebar-footer");

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use saseon_kit::test::TestWindowExt as _;

    use super::*;
    use crate::theme::{Scheme, ThemeMode};

    struct Probe {
        collapsed: bool,
    }

    fn sidebar(id: &'static str, collapsed: bool) -> Sidebar<SidebarGroup<SidebarMenu>> {
        Sidebar::new(id)
            .collapsed(collapsed)
            .header(SidebarHeader::new().child("Workspace"))
            .child(
                SidebarGroup::new("Library").child(
                    SidebarMenu::new()
                        .child(
                            SidebarMenuItem::new("Inbox")
                                .icon(IconName::Inbox)
                                .active(true),
                        )
                        .child(
                            SidebarMenuItem::new("Folders")
                                .icon(IconName::Folder)
                                .default_open(true)
                                .children([
                                    SidebarMenuItem::new("Work"),
                                    SidebarMenuItem::new("Old").disable(true),
                                ]),
                        )
                        .child(
                            SidebarMenuItem::new("Starred")
                                .icon(IconName::Star)
                                .context_menu(|menu, _, _| menu.label("Remove")),
                        ),
                ),
            )
            .footer(SidebarFooter::new().child("Ann"))
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .bg(cx.theme().ground())
                .child(sidebar("places", self.collapsed))
                .child(sidebar("folded", true))
        }
    }

    crate::test::states!(
        |_, _| Probe { collapsed: false },
        (340., 260.),
        [
            "places-0-0-0",
            "places-0-0-1-0",
            "places-0-0-2",
            "folded-0-0-0"
        ]
    );

    fn opened(cx: &mut TestAppContext) -> (Entity<Probe>, VisualTestContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = crate::test::open(cx, |_, _| Probe { collapsed: false });
        window.simulate_resize(gpui::size(px(340.), px(260.)));
        window.run_until_parked();
        (probe, window)
    }

    fn focused(window: &mut VisualTestContext) -> String {
        crate::test::a11y_tree(window)
            .lines()
            .find(|line| line.contains("focused"))
            .unwrap_or_default()
            .to_owned()
    }

    #[gpui::test]
    fn the_arrows_go_along_the_rows_and_left_closes_a_submenu(cx: &mut TestAppContext) {
        let (_, mut window) = opened(cx);
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(
            focused(&mut window).contains("Inbox"),
            "{}",
            focused(&mut window)
        );
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert!(focused(&mut window).contains("Folders"));
        window.update(|window, cx| window.press("left", cx));
        window.run_until_parked();
        assert!(focused(&mut window).contains("expanded=false"));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert!(
            focused(&mut window).contains("Starred"),
            "the closed submenu's rows are passed by"
        );
    }

    #[gpui::test]
    fn a_row_inside_a_tall_group_reveals_once_without_focus(cx: &mut TestAppContext) {
        struct Tall {
            scroll: gpui::ListState,
            row: SidebarMenuItem,
        }
        impl Render for Tall {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let menu = SidebarMenu::new()
                    .children((0..9).map(|_| SidebarMenuItem::new("Other")))
                    .child(self.row.clone());
                Sidebar::new("pages")
                    .track_scroll(&self.scroll)
                    .child(SidebarGroup::new("Group").child(menu))
            }
        }
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (view, mut window) = crate::test::open(cx, |_, _| Tall {
            scroll: gpui::ListState::new(1, gpui::ListAlignment::Top, px(120.)),
            row: SidebarMenuItem::new("Last")
                .id("last")
                .active(true)
                .border_1(),
        });
        window.simulate_resize(gpui::size(px(340.), px(130.)));
        window.run_until_parked();
        let bottom = |w: &mut VisualTestContext| w.debug_bounds("last").expect("last row").bottom();
        assert!(bottom(&mut window) > px(130.));
        view.update(&mut window, |this, cx| {
            this.row = this.row.clone().request_reveal(true);
            cx.notify();
        });
        window.run_until_parked();
        assert!(bottom(&mut window) <= px(130.));
        view.update(&mut window, |this, cx| {
            this.scroll.scroll_to(gpui::ListOffset::default());
            cx.notify();
        });
        window.run_until_parked();
        assert!(bottom(&mut window) > px(130.));
    }

    /// The last row has a menu of its own, which is one more box around it.
    #[gpui::test]
    fn a_row_out_of_sight_comes_into_view_with_the_focus(cx: &mut TestAppContext) {
        let (_, mut window) = opened(cx);
        window.simulate_resize(gpui::size(px(340.), px(130.)));
        window.run_until_parked();
        let is_in_view = |window: &mut VisualTestContext| {
            let mut bounds = |selector| window.debug_bounds(selector).expect(selector);
            let (row, rows) = (bounds("places-0-0-2"), bounds("scrollbar-overlay"));
            row.top() >= rows.top() && row.bottom() <= rows.bottom()
        };
        assert!(!is_in_view(&mut window));
        for key in ["tab", "down", "down", "down"] {
            window.update(|window, cx| window.press(key, cx));
            window.run_until_parked();
        }
        assert!(focused(&mut window).contains("Starred"));
        assert!(is_in_view(&mut window));
    }
}

#[cfg(test)]
mod kit_shape {
    use gpui::{Context, Render};

    use super::*;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().flex().bg(cx.theme().ground()).child(
                Sidebar::new("kit").child(
                    SidebarGroup::new("Library").child(
                        SidebarMenu::new()
                            .child(
                                SidebarMenuItem::new("Styled")
                                    .h(px(40.))
                                    .label_style(StyleRefinement::default().pl(px(8.)))
                                    .context_menu(|menu, _, _| menu.label("About")),
                            )
                            .child(SidebarMenuItem::new("Plain")),
                    ),
                ),
            )
        }
    }

    crate::test::states!(|_, _| Probe, (300., 200.), ["kit-0-0-0", "kit-0-0-1"]);
}
