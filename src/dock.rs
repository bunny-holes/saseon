//! Panels in tabs and splits that the user rearranges by dragging their tabs, round a centre and up to three docks
//! (left, right and bottom) that open, close and resize: GPUI Kit's `dock`.
//!
//! The layout, its persistence, the drags and the drops are the behaviour layer's ([`DockArea`], [`DockLayout`]);
//! [`DockSkin`] draws it in saseon's lines. Each tab group is a strip of tabs on panel2 with a hair under it, the shown
//! tab on the panel, others muted; a drop's place is shown as the selection; a split's divider and a dock's edge are
//! the dividers of [`resizable`](crate::resizable).
//!
//! A panel implements the behaviour layer's [`BasePanel`] and saseon's [`Panel`], which gives its tab its title, and is
//! put in a layout with [`panel_handle`]. A panel put in bare (`DockLayout::panel`) still docks; its tab shows its
//! `panel_name`.
//!
//! ```
//! use gpui::{AppContext as _, Context, Entity, Window};
//! use saseon::dock::{DockArea, DockLayout, DockSkin};
//!
//! fn area(window: &mut Window, cx: &mut Context<impl 'static>) -> Entity<DockArea> {
//!     DockSkin::dock_area("workspace", Some(1), window, cx)
//! }
//! ```

use std::any::Any;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, AnyView, App, AppContext as _, Context, Div, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::HandleEdge;
use gpui_base::dock::{
    DockAreaRenderer, DockContext, DragPanel, DropIndicator, TabGroupContext, TabGroupRenderer,
};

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
use crate::resizable::{resize_handle, resize_handle_appearance};
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{Sizable as _, Size};

/// The height of a tab group's strip.
const STRIP: f32 = 32.;

/// The presentation half of a panel, beside [`BasePanel`]: what its tab says.
pub trait Panel: BasePanel {
    /// The words on the panel's tab.
    fn title(&self, cx: &App) -> SharedString;
}

/// A panel's handle with its title: what [`panel_handle`] gives the layout, so the skin can read the title back.
trait TitledView: BasePanelView {
    fn title(&self, cx: &App) -> SharedString;
}

impl<P: Panel> TitledView for Entity<P> {
    fn title(&self, cx: &App) -> SharedString {
        self.read(cx).title(cx)
    }
}

/// The handle the layout holds for a [`Panel`]: concrete, so the skin finds it again behind the behaviour layer's
/// `Arc<dyn PanelView>` by a downcast, which is the one way back Rust has.
struct Titled(Arc<dyn TitledView>);

impl BasePanelView for Titled {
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

/// `panel` as a layout holds it, its tab titled by [`Panel::title`]: give it to `DockLayout::panel_view` or
/// `DockArea::add_panel_view`, or return it from a [`register_panel`] builder.
pub fn panel_handle<P: Panel>(panel: Entity<P>) -> Arc<dyn BasePanelView> {
    Arc::new(Titled(Arc::new(panel)))
}

/// What a panel's tab says: its [`Panel::title`], or the `panel_name` of one put in bare.
fn title(panel: &Arc<dyn BasePanelView>, cx: &App) -> SharedString {
    panel.as_any().downcast_ref::<Titled>().map_or_else(
        || SharedString::new_static(panel.panel_name(cx)),
        |titled| titled.0.title(cx),
    )
}

/// saseon's look for a [`DockArea`]: install it with `DockArea::with_renderer(DockSkin::new())`, or build the area
/// with it at once by [`DockSkin::dock_area`].
pub struct DockSkin;

impl DockSkin {
    /// The skin, to give `DockArea::with_renderer`.
    pub fn new() -> Rc<Self> {
        Rc::new(Self)
    }

    /// A [`DockArea`] drawn in saseon's lines. `version` is the layout's, which a saved [`DockAreaState`] is checked
    /// against.
    pub fn dock_area(
        id: impl Into<SharedString>,
        version: Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<DockArea> {
        cx.new(|cx| DockArea::new(id, version, window, cx).with_renderer(Self::new()))
    }
}

/// What a dock's edge carries while it is dragged: which dock it resizes.
#[derive(Clone, Copy)]
struct DockResize(DockPlacement);

impl Render for DockResize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

/// A tab while it is dragged: its title in a small box over the pointer.
struct DraggedTab(SharedString);

impl Render for DraggedTab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        div()
            .h(px(STRIP))
            .px(px(12.))
            .flex()
            .items_center()
            .fill(Fill::Panel, &theme)
            .rule(Side::Around, Tone::Ink, &theme)
            .step(Step::Body)
            .child(self.0.clone())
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
        div()
            .flex()
            .size_full()
            .relative()
            .child(content)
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
        Rc::new(Self)
    }
}

impl TabGroupRenderer for DockSkin {
    fn frame(&self, _: &TabGroupContext, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        div().id("tab-group").bg(cx.theme().panel())
    }

    fn render_tab_bar(&self, group: &TabGroupContext, _: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let tabs: Vec<AnyElement> = group
            .panels()
            .iter()
            .enumerate()
            .filter(|(_, panel)| panel.visible(cx))
            .map(|(ix, panel)| {
                let id = panel.panel_id(cx);
                let name = title(panel, cx);
                let shown = ix == group.active_ix();
                let closable = group.is_panel_closable(id, cx);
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
                    .aria_label(name.clone())
                    .aria_selected(shown)
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .h_full()
                    .pl(px(12.))
                    .pr(px(if closable { 4. } else { 12. }))
                    .rule(Side::Right, Tone::Hair, &theme)
                    .step(Step::Body)
                    .map(|tab| {
                        if shown {
                            tab.fill(Fill::Panel, &theme)
                        } else {
                            tab.tone(Tone::Muted, &theme)
                                .cursor_pointer()
                                .hover(move |tab| tab.text_color(theme.ink()))
                        }
                    })
                    .on_click(move |_, window, cx| choose.select_tab(ix, window, cx))
                    .when_some(drag, |tab, drag| {
                        let name = name.clone();
                        tab.on_drag(drag, move |_, _, _, cx| {
                            cx.new(|_| DraggedTab(name.clone()))
                        })
                    })
                    .on_drop(move |drag: &DragPanel, window, cx| {
                        drop.drop_panel(drag.clone(), Some(ix), true, window, cx);
                    })
                    .child(name)
                    .when(closable, |tab| {
                        tab.child(
                            Button::icon_only(
                                ("dock-close", id.as_u64()),
                                IconName::Close,
                                "Close",
                            )
                            .ghost()
                            .tab_stop(false)
                            .with_size(Size::XSmall)
                            .on_click(move |_, window, cx| close.close(id, window, cx)),
                        )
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
            .h(px(STRIP))
            .w_full()
            .fill(Fill::Panel2, &theme)
            .rule(Side::Bottom, Tone::Hair, &theme)
            .children(tabs)
            .child(div().id("dock-tabs-rest").flex_1().h_full().on_drop(
                move |drag: &DragPanel, window, cx| {
                    rest.drop_panel(drag.clone(), None, true, window, cx);
                },
            ))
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
                .rule(Side::Around, Tone::Ink, &theme)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{EventEmitter, Focusable, TestAppContext};

    use super::*;
    use crate::theme::{Scheme, ThemeMode};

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
        fn title(&self, _: &App) -> SharedString {
            self.name.into()
        }
    }

    /// Files in a left dock, two pages in tabs beside a third, and a log in the bottom dock.
    struct Probe {
        area: Entity<DockArea>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let area = DockSkin::dock_area("workspace", Some(1), window, cx);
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
