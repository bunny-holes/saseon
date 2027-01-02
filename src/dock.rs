//! Panels in tabs and splits that the user rearranges by dragging their tabs, round a centre and up to three docks
//! (left, right and bottom) that open, close and resize: GPUI Kit's `dock`.
//!
//! The layout, its persistence, the drags and the drops are the behaviour layer's ([`DockArea`], [`DockLayout`]);
//! [`DockSkin`] draws it in saseon's lines. Each tab group is a strip of tabs on panel2 with a hair under it, the shown
//! tab on the panel, others muted; a drop's place is shown as the selection; a split's divider and a dock's edge are
//! the dividers of [`resizable`](crate::resizable).
//!
//! A panel implements the behaviour layer's [`BasePanel`] and GPUI Kit's [`Panel`], which gives its tab its title, its
//! toolbar and its menu, and is put in a layout with [`panel_handle`]. A panel put in bare (`DockLayout::panel`) still
//! docks; its tab shows its `panel_name`.
//!
//! ```
//! use saseon::{Context, Entity, Window};
//! use saseon::dock::{DockArea, DockSkin};
//!
//! fn area<V: 'static>(window: &mut Window, cx: &mut Context<V>) -> Entity<DockArea> {
//!     let (area, _skin) = DockSkin::dock_area("workspace", Some(1), window, cx);
//!     area
//! }
//! ```

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, AnyView, App, AppContext as _, Context, Div, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_base::HandleEdge;

/// The behaviour half of a panel: its name for persistence, whether it can be closed, and the calls it is told of.
pub use gpui_base::dock::Panel as BasePanel;
/// The object-safe form of [`BasePanel`], which a layout holds.
pub use gpui_base::dock::PanelView as BasePanelView;
pub use gpui_base::dock::{
    DockArea, DockAreaState, DockEvent, DockLayout, DockPlacement, PanelBuildContext, PanelEvent,
    PanelId, PanelRegistry, PanelState, TabGroup, register_panel,
};

use crate::button::{Button, ButtonVariants as _};
use crate::icon::IconName;
use crate::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use crate::resizable::{resize_handle, resize_handle_appearance};
use crate::styled::{Side, ThemeStyled as _};
use crate::tab::TabVariant;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{Sizable as _, component::Size};

/// The height of a tab group's strip.
const STRIP: f32 = 32.;

gpui::actions!(
    dock,
    [
        /// Zooms the focused panel to fill the area, or back.
        ToggleZoom,
        /// Closes the focused panel.
        ClosePanel
    ]
);

/// Whether a group of one panel draws a plain title or a full tab bar, as GPUI Kit has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PanelStyle {
    /// A tab bar when the group holds several panels, the title alone when it holds one.
    #[default]
    Auto,
    /// Always a tab bar.
    TabBar,
}

/// The colours a panel asks for its title, as GPUI Kit has it. saseon draws a title in its own tokens and keeps these
/// for an app that reads them back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TitleStyle {
    /// The title's ground.
    pub background: gpui::Hsla,
    /// The title's words.
    pub foreground: gpui::Hsla,
}

/// Where a panel offers its zoom: in its title bar's menu, as a button in its toolbar, or both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PanelControl {
    /// Both a toolbar button and a menu entry.
    Both,
    /// A menu entry.
    #[default]
    Menu,
    /// A toolbar button.
    Toolbar,
}

impl PanelControl {
    /// Whether it shows a toolbar button.
    #[inline]
    pub fn toolbar_visible(&self) -> bool {
        matches!(self, Self::Both | Self::Toolbar)
    }

    /// Whether it shows a menu entry.
    #[inline]
    pub fn menu_visible(&self) -> bool {
        matches!(self, Self::Both | Self::Menu)
    }
}

/// What a panel draws, on top of the behaviour [`BasePanel`] defines: GPUI Kit's `Panel`. Everything has a default, so
/// a panel that implements only this trait's name gets its `panel_name` for a title and no chrome.
pub trait Panel: BasePanel {
    /// The short name a tab shows where there is no room for the title.
    fn tab_name(&self, cx: &App) -> Option<SharedString> {
        let _ = cx;
        None
    }

    /// The panel's title: an element, so it can carry an icon or a badge.
    fn title(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = (window, cx);
        self.panel_name()
    }

    /// Colours for the title, for a panel whose tab should stand out.
    fn title_style(&self, cx: &App) -> Option<TitleStyle> {
        let _ = cx;
        None
    }

    /// An element at the end of the title bar.
    fn title_suffix(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement> {
        let _ = (window, cx);
        None::<Div>
    }

    /// Buttons in the title bar's toolbar.
    fn toolbar_buttons(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Vec<Button>> {
        let _ = (window, cx);
        None
    }

    /// The entries the panel adds to its title bar's menu.
    fn dropdown_menu(
        &mut self,
        menu: PopupMenu,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> PopupMenu {
        let _ = (window, cx);
        menu
    }

    /// Where the zoom is offered, or `None` for nowhere: then the panel is never zoomed.
    fn zoom_control(&self, cx: &App) -> Option<PanelControl> {
        let _ = cx;
        Some(PanelControl::Menu)
    }

    /// Whether the group pads the panel's content inside a tab bar.
    fn inner_padding(&self, cx: &App) -> bool {
        let _ = cx;
        true
    }

    /// Whether the group draws a title bar over this panel when it is the group's only one.
    fn title_bar(&self, cx: &App) -> bool {
        let _ = cx;
        true
    }
}

/// The object-safe form of [`Panel`], the presentation half of the handle a skin holds.
pub trait PanelView: BasePanelView {
    /// [`Panel::tab_name`].
    fn tab_name(&self, cx: &App) -> Option<SharedString>;
    /// [`Panel::title`].
    fn title(&self, window: &mut Window, cx: &mut App) -> AnyElement;
    /// [`Panel::title_style`].
    fn title_style(&self, cx: &App) -> Option<TitleStyle>;
    /// [`Panel::title_suffix`].
    fn title_suffix(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement>;
    /// [`Panel::toolbar_buttons`].
    fn toolbar_buttons(&self, window: &mut Window, cx: &mut App) -> Option<Vec<Button>>;
    /// [`Panel::dropdown_menu`].
    fn dropdown_menu(&self, menu: PopupMenu, window: &mut Window, cx: &mut App) -> PopupMenu;
    /// [`Panel::zoom_control`].
    fn zoom_control(&self, cx: &App) -> Option<PanelControl>;
    /// [`Panel::inner_padding`].
    fn inner_padding(&self, cx: &App) -> bool;
    /// [`Panel::title_bar`].
    fn title_bar(&self, cx: &App) -> bool;
}

impl<T: Panel> PanelView for Entity<T> {
    fn tab_name(&self, cx: &App) -> Option<SharedString> {
        self.read(cx).tab_name(cx)
    }

    fn title(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        self.update(cx, |this, cx| this.title(window, cx).into_any_element())
    }

    fn title_style(&self, cx: &App) -> Option<TitleStyle> {
        self.read(cx).title_style(cx)
    }

    fn title_suffix(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        self.update(cx, |this, cx| {
            this.title_suffix(window, cx)
                .map(IntoElement::into_any_element)
        })
    }

    fn toolbar_buttons(&self, window: &mut Window, cx: &mut App) -> Option<Vec<Button>> {
        self.update(cx, |this, cx| this.toolbar_buttons(window, cx))
    }

    fn dropdown_menu(&self, menu: PopupMenu, window: &mut Window, cx: &mut App) -> PopupMenu {
        self.update(cx, |this, cx| this.dropdown_menu(menu, window, cx))
    }

    fn zoom_control(&self, cx: &App) -> Option<PanelControl> {
        self.read(cx).zoom_control(cx)
    }

    fn inner_padding(&self, cx: &App) -> bool {
        self.read(cx).inner_padding(cx)
    }

    fn title_bar(&self, cx: &App) -> bool {
        self.read(cx).title_bar(cx)
    }
}

/// The handle the layout holds for a [`Panel`]: concrete, so the skin finds the panel's presentation again behind the
/// behaviour layer's `Arc<dyn PanelView>` by a downcast, which is the one way back Rust has.
#[derive(Clone)]
pub struct PanelHandle(Arc<dyn PanelView>);

impl PanelHandle {
    /// The handle of `panel`.
    pub fn new<P: Panel>(panel: Entity<P>) -> Self {
        Self(Arc::new(panel))
    }

    /// The handle of a presentation already erased.
    pub fn from_view(panel: Arc<dyn PanelView>) -> Self {
        Self(panel)
    }

    /// The handle behind one of the behaviour layer's, or `None` for a panel put in bare.
    pub fn of(panel: &Arc<dyn BasePanelView>) -> Option<&Self> {
        panel.as_any().downcast_ref::<Self>()
    }

    /// The presentation, cloned out, for a callback that outlives the frame.
    pub fn panel(&self) -> Arc<dyn PanelView> {
        self.0.clone()
    }
}

impl std::ops::Deref for PanelHandle {
    type Target = dyn PanelView;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

impl BasePanelView for PanelHandle {
    fn panel_name(&self, cx: &App) -> &'static str {
        self.0.panel_name(cx)
    }
    fn panel_id(&self, cx: &App) -> PanelId {
        self.0.panel_id(cx)
    }
    fn closable(&self, cx: &App) -> bool {
        self.0.closable(cx)
    }
    fn zoomable(&self, cx: &App) -> bool {
        self.0.zoomable(cx)
    }
    fn visible(&self, cx: &App) -> bool {
        self.0.visible(cx)
    }
    fn set_active(&self, active: bool, window: &mut Window, cx: &mut App) {
        self.0.set_active(active, window, cx);
    }
    fn set_zoomed(&self, zoomed: bool, window: &mut Window, cx: &mut App) {
        self.0.set_zoomed(zoomed, window, cx);
    }
    fn on_added_to(&self, group: WeakEntity<TabGroup>, window: &mut Window, cx: &mut App) {
        self.0.on_added_to(group, window, cx);
    }
    fn on_removed(&self, window: &mut Window, cx: &mut App) {
        self.0.on_removed(window, cx);
    }
    fn view(&self) -> AnyView {
        self.0.view()
    }
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.0.focus_handle(cx)
    }
    fn dump(&self, cx: &App) -> PanelState {
        self.0.dump(cx)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `panel` as a layout holds it, with its presentation: give it to `DockLayout::panel_view` or
/// `DockArea::add_panel_view`, or return it from a [`register_panel`] builder.
pub fn panel_handle<P: Panel>(panel: Entity<P>) -> Arc<dyn BasePanelView> {
    Arc::new(PanelHandle::new(panel))
}

/// The words for a panel's tab, as assistive technology reads it: its [`Panel::tab_name`], or its `panel_name`.
fn tab_words(panel: &Arc<dyn BasePanelView>, cx: &App) -> SharedString {
    PanelHandle::of(panel)
        .and_then(|handle| handle.tab_name(cx))
        .unwrap_or_else(|| SharedString::new_static(panel.panel_name(cx)))
}

/// A panel's title: its [`Panel::title`], or the `panel_name` of one put in bare.
fn title_of(panel: &Arc<dyn BasePanelView>, window: &mut Window, cx: &mut App) -> AnyElement {
    match PanelHandle::of(panel) {
        Some(handle) => handle.title(window, cx),
        None => panel.panel_name(cx).into_any_element(),
    }
}

/// A dock the user opened or closed with one of [`DockSkin`]'s controls. A [`DockArea`] drawn by the skin emits it
/// after the dock changed; the area's own setters do not, so an app tells a user's toggle from its own.
pub struct DockToggleEvent {
    placement: DockPlacement,
    open: bool,
}

impl DockToggleEvent {
    /// The dock that was toggled.
    pub fn placement(&self) -> DockPlacement {
        self.placement
    }

    /// Whether it is open now.
    pub fn is_open(&self) -> bool {
        self.open
    }
}

impl gpui::EventEmitter<DockToggleEvent> for DockArea {}

/// What the skin's parts share: the area it draws and the settings an app changes through [`DockSkin`].
struct SkinShared {
    area: WeakEntity<DockArea>,
    panel_style: Cell<PanelStyle>,
    tab_variant: Cell<TabVariant>,
    toggle_button_visible: Cell<bool>,
    close_button_visible: Cell<bool>,
    collapsed_tab_bar_visible: Cell<bool>,
    split_divider_line_visible: Cell<bool>,
}

impl SkinShared {
    /// Redraws the area after a setting changed: the skin is no entity, so nothing else would notice.
    fn notify(&self, cx: &mut App) {
        _ = self.area.update(cx, |_, cx| cx.notify());
    }
}

/// saseon's look for a [`DockArea`], and the handle its settings are changed through, as GPUI Kit's `DockSkin`: build
/// the area with it at once by [`DockSkin::dock_area`], or install [`DockSkin::new`] while the area is made.
pub struct DockSkin {
    shared: Rc<SkinShared>,
}

impl DockSkin {
    /// A [`DockArea`] drawn in saseon's lines, and its skin. `version` is the layout's, which a saved
    /// [`DockAreaState`] is checked against.
    ///
    /// # Panics
    ///
    /// Never: the area's constructor runs before `cx.new` returns, and it makes the skin.
    pub fn dock_area(
        id: impl Into<SharedString>,
        version: Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> (Entity<DockArea>, Rc<Self>) {
        let mut skin = None;
        let area = cx.new(|cx| {
            let this = Self::new(cx);
            skin = Some(this.clone());
            DockArea::new(id, version, window, cx).with_renderer(this)
        });
        (
            area,
            skin.expect("DockSkin::new ran inside the constructor"),
        )
    }

    /// The skin of the area being made in `cx`, to give `DockArea::with_renderer`.
    pub fn new(cx: &mut Context<DockArea>) -> Rc<Self> {
        Rc::new(Self {
            shared: Rc::new(SkinShared {
                area: cx.weak_entity(),
                panel_style: Cell::new(PanelStyle::default()),
                tab_variant: Cell::new(TabVariant::default()),
                toggle_button_visible: Cell::new(true),
                close_button_visible: Cell::new(false),
                collapsed_tab_bar_visible: Cell::new(true),
                split_divider_line_visible: Cell::new(true),
            }),
        })
    }

    /// Whether a group of one panel draws its title alone or a tab bar.
    pub fn panel_style(&self) -> PanelStyle {
        self.shared.panel_style.get()
    }

    /// Sets [`Self::panel_style`].
    pub fn set_panel_style(&self, style: PanelStyle, cx: &mut App) {
        self.shared.panel_style.set(style);
        self.shared.notify(cx);
    }

    /// The selection mark shared by this dock's tab strips.
    pub fn tab_variant(&self) -> TabVariant {
        self.shared.tab_variant.get()
    }

    /// Change how the selected tab is marked without rebuilding the layout.
    pub fn set_tab_variant(&self, variant: TabVariant, cx: &mut App) {
        if self.shared.tab_variant.replace(variant) != variant {
            self.shared.notify(cx);
        }
    }

    /// Whether a dock's tab bar carries the button that closes the dock.
    pub fn is_toggle_button_visible(&self) -> bool {
        self.shared.toggle_button_visible.get()
    }

    /// Sets [`Self::is_toggle_button_visible`].
    pub fn set_toggle_button_visible(&self, visible: bool, cx: &mut App) {
        self.shared.toggle_button_visible.set(visible);
        self.shared.notify(cx);
    }

    /// Whether every tab shows its close button, not only the chosen one.
    pub fn set_close_button_visible(&self, visible: bool, cx: &mut App) {
        self.shared.close_button_visible.set(visible);
        self.shared.notify(cx);
    }

    /// Whether a closed bottom dock still shows its strip of tabs.
    pub fn is_collapsed_tab_bar_visible(&self) -> bool {
        self.shared.collapsed_tab_bar_visible.get()
    }

    /// Sets [`Self::is_collapsed_tab_bar_visible`].
    pub fn set_collapsed_tab_bar_visible(&self, visible: bool, cx: &mut App) {
        self.shared.collapsed_tab_bar_visible.set(visible);
        self.shared.notify(cx);
    }

    /// Whether a split's divider draws its line.
    pub fn is_split_divider_line_visible(&self) -> bool {
        self.shared.split_divider_line_visible.get()
    }

    /// Sets [`Self::is_split_divider_line_visible`].
    pub fn set_split_divider_line_visible(&self, visible: bool, cx: &mut App) {
        self.shared.split_divider_line_visible.set(visible);
        self.shared.notify(cx);
    }
}

/// Toggles `placement`'s dock for the user, and says so with a [`DockToggleEvent`].
fn toggle_dock(shared: &SkinShared, placement: DockPlacement, window: &mut Window, cx: &mut App) {
    _ = shared.area.update(cx, |area, cx| {
        let was_open = area.is_dock_open(placement);
        area.toggle_dock(placement, window, cx);
        let open = area.is_dock_open(placement);
        if open != was_open {
            cx.emit(DockToggleEvent { placement, open });
        }
    });
}

/// What a dock's edge carries while it is dragged: which dock it resizes.
#[derive(Clone, Copy)]
struct DockResize(DockPlacement);

impl Render for DockResize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

/// What follows the pointer while a panel is dragged: its title in a small box, as GPUI Kit's `DragPanelPreview`.
pub struct DragPanelPreview {
    panel: Arc<dyn BasePanelView>,
}

impl Render for DragPanelPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        div()
            .id("drag-panel")
            .h(unit(STRIP))
            .px(unit(12.))
            .flex()
            .items_center()
            .fill(Fill::Panel, &theme)
            .rule(Side::Around, Tone::Hair, &theme)
            .rounded(crate::draw::Radius::Key)
            .step(Step::Body)
            .child(title_of(&self.panel, window, cx))
    }
}

impl DockAreaRenderer for DockSkin {
    fn frame(&self, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        div().id("dock-area").size_full().bg(cx.theme().panel())
    }

    fn render_split_handle(
        &self,
        handle: &gpui_base::ResizeHandleContext,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        resize_handle_appearance()(handle, window, cx)
    }

    fn render_dock(
        &self,
        dock: &DockContext,
        content: AnyElement,
        _: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let placement = dock.placement();
        let physical = placement.physical(gpui_base::LayoutDirection::global(cx));
        // One id per dock: the docks draw under one parent, and a shared id would share the handles' state.
        let id = match placement {
            DockPlacement::Left => "dock-edge-left",
            DockPlacement::Right => "dock-edge-right",
            DockPlacement::Bottom => "dock-edge-bottom",
            DockPlacement::Center => "dock-edge-center",
        };
        // The dock clips to its box, so its edge lies inside it: the left dock's at its end, the others' at their
        // start.
        let edge = match physical {
            DockPlacement::Left => HandleEdge::Trailing,
            _ => HandleEdge::Leading,
        };
        let moving = dock.clone();
        let ending = dock.clone();
        let shared = self.shared.clone();
        let toggle =
            (placement != DockPlacement::Center && self.is_toggle_button_visible()).then(|| {
                Button::icon_only(
                    match placement {
                        DockPlacement::Left => "dock-close-left",
                        DockPlacement::Right => "dock-close-right",
                        _ => "dock-close-bottom",
                    },
                    IconName::PanelLeft,
                    "Close the dock",
                )
                .ghost()
                .tab_stop(false)
                .with_size(Size::XSmall)
                .on_click(move |_, window, cx| toggle_dock(&shared, placement, window, cx))
            });
        div()
            .flex()
            .size_full()
            .relative()
            .child(content)
            .when_some(toggle, |dock, toggle| {
                dock.child(
                    div()
                        .absolute()
                        .bottom(unit(4.))
                        .left(unit(4.))
                        .child(toggle),
                )
            })
            .child(
                resize_handle::<DockResize, DockResize>(id, placement.axis())
                    .inside(edge)
                    .on_drag(DockResize(placement), |drag, _, _, cx| {
                        cx.stop_propagation();
                        cx.new(|_| *drag)
                    }),
            )
            .on_drag_move(move |event: &gpui::DragMoveEvent<DockResize>, window, cx| {
                if event.drag(cx).0 == placement {
                    moving.resize_to(event.event.position, window, cx);
                }
            })
            .on_drop(move |drag: &DockResize, window, cx| {
                if drag.0 == placement {
                    ending.end_resize(window, cx);
                }
            })
            .into_any_element()
    }

    fn tab_group_renderer(&self) -> Rc<dyn TabGroupRenderer> {
        Rc::new(TabBar(self.shared.clone()))
    }
}

/// The skin of each tab group: its strip of tabs, and the chosen panel's toolbar and menu at the strip's end.
struct TabBar(Rc<SkinShared>);

impl TabBar {
    /// The chosen panel's own buttons, its zoom where it offers one, and its menu, at the end of the strip.
    fn toolbar(group: &TabGroupContext, window: &mut Window, cx: &mut App) -> Div {
        let bar = div()
            .flex()
            .items_center()
            .gap(unit(2.))
            .px(unit(4.))
            .h_full();
        let Some(panel) = group.active_panel() else {
            return bar;
        };
        let Some(handle) = PanelHandle::of(panel).cloned() else {
            return bar;
        };
        let zoom = handle.zoom_control(cx).filter(|_| handle.zoomable(cx));
        let closable = group.is_panel_closable(handle.panel_id(cx), cx);
        let suffix = handle.title_suffix(window, cx);
        let buttons = handle.toolbar_buttons(window, cx).unwrap_or_default();
        let zoomed = group.is_zoomed();
        let zooming = group.clone();
        let menu_group = group.clone();
        let presentation = handle.panel();
        let id = handle.panel_id(cx);
        bar.children(suffix)
            .children(
                buttons
                    .into_iter()
                    .map(|button| button.ghost().with_size(Size::XSmall).into_any_element()),
            )
            .when(zoom.is_some_and(|zoom| zoom.toolbar_visible()), |bar| {
                bar.child(
                    Button::icon_only(
                        "dock-zoom",
                        if zoomed {
                            IconName::Minimize
                        } else {
                            IconName::Maximize
                        },
                        if zoomed { "Zoom out" } else { "Zoom in" },
                    )
                    .ghost()
                    .tab_stop(false)
                    .with_size(Size::XSmall)
                    .on_click(move |_, window, cx| zooming.toggle_zoom(window, cx)),
                )
            })
            .child(
                Button::icon_only("dock-menu", IconName::Ellipsis, "Panel menu")
                    .ghost()
                    .tab_stop(false)
                    .with_size(Size::XSmall)
                    .dropdown_menu(move |menu, window, cx| {
                        let mut menu = presentation.dropdown_menu(menu, window, cx);
                        if zoom.is_some_and(|zoom| zoom.menu_visible()) {
                            let group = menu_group.clone();
                            menu = menu.item(
                                PopupMenuItem::new(if zoomed { "Zoom out" } else { "Zoom in" })
                                    .on_click(move |_, window, cx| group.toggle_zoom(window, cx)),
                            );
                        }
                        if closable {
                            let group = menu_group.clone();
                            menu = menu.item(
                                PopupMenuItem::new("Close")
                                    .on_click(move |_, window, cx| group.close(id, window, cx)),
                            );
                        }
                        menu
                    }),
            )
    }
}

impl TabGroupRenderer for TabBar {
    fn frame(&self, _: &TabGroupContext, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        div().id("tab-group").bg(cx.theme().panel())
    }

    fn render_tab_bar(
        &self,
        group: &TabGroupContext,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let every_close = self.0.close_button_visible.get();
        let variant = self.0.tab_variant.get();
        // A group of one whose panel draws its own chrome has no bar.
        let shown_panels = group
            .panels()
            .iter()
            .filter(|panel| panel.visible(cx))
            .count();
        if shown_panels == 1
            && group
                .active_panel()
                .and_then(PanelHandle::of)
                .is_some_and(|handle| !handle.title_bar(cx))
        {
            return gpui::Empty.into_any_element();
        }
        let shown: Vec<(usize, Arc<dyn BasePanelView>)> = group
            .panels()
            .iter()
            .enumerate()
            .filter(|(_, panel)| panel.visible(cx))
            .map(|(ix, panel)| (ix, panel.clone()))
            .collect();
        let tabs: Vec<AnyElement> = shown
            .iter()
            .map(|(ix, panel)| {
                let ix = *ix;
                let id = panel.panel_id(cx);
                let name = tab_words(panel, cx);
                let shown = ix == group.active_ix();
                let closable = group.is_panel_closable(id, cx) && (shown || every_close);
                let mark = if shown {
                    variant.mark(gpui::Axis::Horizontal, STRIP, cx)
                } else {
                    None
                };
                let inverted = mark.as_ref().is_some_and(|mark| mark.inverted);
                let label = crate::theme::making(inverted, cx, |cx| title_of(panel, window, cx));
                let dragged = panel.clone();
                let drag = group
                    .is_draggable()
                    .then(|| group.drag_panel(ix, cx))
                    .flatten();
                let choose = group.clone();
                let close = group.clone();
                let drop = group.clone();
                div()
                    .id(("dock-tab", id.as_u64()))
                    .debug_selector({
                        let name = name.clone();
                        move || format!("dock-tab-{name}")
                    })
                    .role(Role::Tab)
                    .aria_label(name)
                    .aria_selected(shown)
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(unit(4.))
                    .h_full()
                    .pl(unit(12.))
                    .pr(unit(if closable { 4. } else { 12. }))
                    .when(variant == TabVariant::Tab, |tab| {
                        tab.rule(Side::Right, Tone::Hair, &theme)
                    })
                    .step(Step::Body)
                    .map(|tab| {
                        if let Some(mark) = mark {
                            let ink = if inverted {
                                theme.onplate()
                            } else {
                                theme.ink()
                            };
                            tab.relative().text_color(ink).child(mark.layer)
                        } else if shown {
                            tab.fill(Fill::Panel, &theme)
                        } else {
                            tab.tone(Tone::Muted, &theme)
                                .cursor_pointer()
                                .hover(move |tab| tab.text_color(theme.ink()))
                        }
                    })
                    .on_click(move |_, window, cx| choose.select_tab(ix, window, cx))
                    .when_some(drag, |tab, drag| {
                        tab.on_drag(drag, move |_, _, _, cx| {
                            let panel = dragged.clone();
                            cx.new(|_| DragPanelPreview { panel })
                        })
                    })
                    .on_drop(move |drag: &DragPanel, window, cx| {
                        drop.drop_panel(drag.clone(), Some(ix), true, window, cx);
                    })
                    .child(crate::theme::turned(inverted, label))
                    .when(closable, |tab| {
                        tab.child(crate::theme::turned(
                            inverted,
                            Button::icon_only(
                                ("dock-close", id.as_u64()),
                                IconName::Close,
                                "Close",
                            )
                            .ghost()
                            .tab_stop(false)
                            .with_size(Size::XSmall)
                            .on_click(move |_, window, cx| close.close(id, window, cx)),
                        ))
                    })
                    .into_any_element()
            })
            .collect();
        let rest = group.clone();
        div()
            .id("dock-tabs")
            .role(Role::TabList)
            .flex_none()
            .flex()
            .h(unit(STRIP))
            .w_full()
            .fill(Fill::Panel2, &theme)
            .rule(Side::Bottom, Tone::Hair, &theme)
            .children(tabs)
            .child(div().id("dock-tabs-rest").flex_1().h_full().on_drop(
                move |drag: &DragPanel, window, cx| {
                    rest.drop_panel(drag.clone(), None, true, window, cx);
                },
            ))
            .child(Self::toolbar(group, window, cx))
            .into_any_element()
    }

    fn render_drop_indicator(
        &self,
        indicator: DropIndicator,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let theme = *cx.theme();
        let to = indicator.to();
        Some(
            div()
                .absolute()
                .left(to.origin().x)
                .top(to.origin().y)
                .w(to.size().width)
                .h(to.size().height)
                .fill(Fill::Selection, &theme)
                .rule(Side::Around, Tone::Accent, &theme)
                .rounded(crate::draw::Radius::Key)
                .into_any_element(),
        )
    }
}

/// The behaviour layer's own, at the names GPUI Kit's `dock` gives them.
pub use gpui_base::dock::{
    AnyDrag, CLOSED_BOTTOM_STRIP, DockAreaRenderer, DockContext, DockSizing, DockState, DragPanel,
    DropIndicator, DropPlaceholderBounds, DropTarget, EditResult, InsertTarget, NodeId, PaneNode,
    PaneRef, PaneTree, PanelBuilder, PanelInfo, PanelSource, RootKind, TabGroupConstraints,
    TabGroupContext, TabGroupEvent, TabGroupRenderer,
};

#[cfg(test)]
mod tests {
    use gpui::{EventEmitter, Focusable, TestAppContext};

    use super::*;
    use crate::theme::{Scheme, ThemeMode};
    use gpui::px;

    /// A panel that says its name.
    struct Page {
        name: &'static str,
        focus: FocusHandle,
    }

    impl Page {
        fn new(name: &'static str, cx: &mut App) -> Entity<Self> {
            cx.new(|cx| Self {
                name,
                focus: cx.focus_handle(),
            })
        }
    }

    impl EventEmitter<PanelEvent> for Page {}

    impl Focusable for Page {
        fn focus_handle(&self, _: &App) -> FocusHandle {
            self.focus.clone()
        }
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(12.))
                .tone(Tone::Muted, cx.theme())
                .child(self.name)
        }
    }

    impl BasePanel for Page {
        fn panel_name(&self) -> &'static str {
            "page"
        }
    }

    impl Panel for Page {
        fn tab_name(&self, _: &App) -> Option<SharedString> {
            Some(self.name.into())
        }

        fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.name
        }
    }

    /// Files in a left dock, two pages in tabs beside a third, and a log in the bottom dock.
    struct Probe {
        area: Entity<DockArea>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            Self::with_variant(TabVariant::Tab, window, cx)
        }

        fn with_variant(variant: TabVariant, window: &mut Window, cx: &mut Context<Self>) -> Self {
            let (area, skin) = DockSkin::dock_area("workspace", Some(1), window, cx);
            skin.set_tab_variant(variant, cx);
            assert_eq!(skin.tab_variant(), variant);
            let files = panel_handle(Page::new("Files", cx));
            let readme = panel_handle(Page::new("README.md", cx));
            let main = panel_handle(Page::new("main.rs", cx));
            let lib = panel_handle(Page::new("lib.rs", cx));
            let log = panel_handle(Page::new("Log", cx));
            area.update(cx, |area, cx| {
                area.set_center(
                    DockLayout::h_split()
                        .child(
                            DockLayout::tabs()
                                .panel_view(readme, cx)
                                .panel_view(main, cx),
                            None,
                        )
                        .child(DockLayout::tabs().panel_view(lib, cx), None),
                    window,
                    cx,
                );
                area.set_dock(
                    DockPlacement::Left,
                    DockLayout::tabs().panel_view(files, cx),
                    window,
                    cx,
                );
                area.set_dock(
                    DockPlacement::Bottom,
                    DockLayout::tabs().panel_view(log, cx),
                    window,
                    cx,
                );
            });
            Self { area }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.area.clone())
        }
    }

    crate::test::states!(
        Probe::new,
        (720., 420.),
        [
            "dock-tab-Files",
            "dock-tab-README.md",
            "dock-tab-main.rs",
            "dock-tab-lib.rs",
            "dock-tab-Log"
        ]
    );

    #[test]
    fn each_variant_draws_a_distinct_selection() {
        let variants = [
            TabVariant::Tab,
            TabVariant::Outline,
            TabVariant::Pill,
            TabVariant::Segmented,
            TabVariant::Underline,
            TabVariant::Folder,
        ];
        let mut frames = std::collections::BTreeSet::new();
        for variant in variants {
            let mut scene = crate::test::SceneTest::new(crate::assets::Assets);
            let frame = scene.draw(gpui::size(px(720.), px(420.)), |window, cx| {
                cx.new(|cx| Probe::with_variant(variant, window, cx))
            });
            assert!(
                frames.insert(frame),
                "{variant:?} repeats another tab variant"
            );
        }
    }

    #[gpui::test]
    fn a_tab_shows_its_panel(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, mut window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(720.), px(420.)));
        window.run_until_parked();
        assert!(
            crate::test::a11y_tree(&mut window)
                .contains("Tab \"README.md\"  on_action=Click selected=true")
        );
        let tab = window
            .debug_bounds("dock-tab-main.rs")
            .expect("the second tab is drawn")
            .center();
        window.simulate_click(tab, gpui::Modifiers::none());
        window.run_until_parked();
        let tree = crate::test::a11y_tree(&mut window);
        assert!(
            tree.contains("Tab \"main.rs\"  on_action=Click selected=true"),
            "{tree}"
        );
    }
}
