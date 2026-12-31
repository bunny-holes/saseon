//! A menu that opens where the right button presses, or from the menu key.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Context, DismissEvent, ElementId, Entity, FocusHandle, Focusable as _,
    InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Point, RenderOnce,
    StyleRefinement, Styled, Subscription, Window, anchored, canvas, deferred, div,
};

use super::PopupMenu;
use crate::theme::floats;

gpui::actions!(
    menu,
    [
        /// Opens the context menu of what has the focus, or of what holds it: Shift-F10, and the menu key.
        ShowContextMenu
    ]
);

pub(crate) type Builder = Rc<dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu>;

/// GPUI Kit's `ContextMenuExt`: give an element a [`PopupMenu`] that opens where the right button presses it, or at
/// its top left corner from [`ShowContextMenu`] while the focus is in it. The element becomes `relative`, to hold the
/// menu without moving.
///
/// ```
/// use saseon::{InteractiveElement as _, IntoElement, ParentElement as _, actions, div};
/// use saseon::menu::ContextMenuExt as _;
///
/// actions!(app, [Copy]);
///
/// # fn view() -> impl IntoElement {
/// div().id("note").child("A note").context_menu(|menu, _, _| menu.menu("Copy", Box::new(Copy)))
/// # }
/// ```
pub trait ContextMenuExt:
    InteractiveElement + ParentElement + Styled + IntoElement + Sized + 'static
{
    /// Open a menu made by `f` on a press of the right button, or from [`ShowContextMenu`].
    #[track_caller]
    fn context_menu(
        mut self,
        f: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> ContextMenu<Self> {
        let caller = std::panic::Location::caller();
        let id = self
            .interactivity()
            .element_id
            .clone()
            .map_or(ElementId::CodeLocation(*caller), |id| {
                ElementId::Name(format!("context-menu-{id}").into())
            });
        ContextMenu {
            id,
            element: self,
            builder: Rc::new(f),
        }
    }
}

impl<E: InteractiveElement + ParentElement + Styled + IntoElement + 'static> ContextMenuExt for E {}

/// An element with a menu, which [`ContextMenuExt::context_menu`] makes.
#[derive(IntoElement)]
pub struct ContextMenu<E: InteractiveElement + ParentElement + Styled + IntoElement + 'static> {
    id: ElementId,
    element: E,
    builder: Builder,
}

impl<E: InteractiveElement + ParentElement + Styled + IntoElement + 'static> ParentElement
    for ContextMenu<E>
{
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.element.extend(elements);
    }
}

impl<E: InteractiveElement + ParentElement + Styled + IntoElement + 'static> Styled
    for ContextMenu<E>
{
    fn style(&mut self) -> &mut StyleRefinement {
        self.element.style()
    }
}

/// Where the element is and the menu while it is open.
#[derive(Default)]
pub(crate) struct State {
    bounds: Bounds<Pixels>,
    menu: Option<(Entity<PopupMenu>, Point<Pixels>)>,
    previous: Option<FocusHandle>,
    dismissal: Option<Subscription>,
}

impl State {
    pub(crate) fn overlay(&self) -> Option<impl IntoElement + use<>> {
        self.menu.clone().map(|(menu, at)| {
            deferred(
                anchored()
                    .position(at)
                    .snap_to_window_with_margin(super::WINDOW_MARGIN)
                    .child(div().child(floats(menu))),
            )
            .with_priority(1)
        })
    }
}

pub(crate) fn open(
    state: &Entity<State>,
    builder: &Builder,
    at: Option<Point<Pixels>>,
    window: &mut Window,
    cx: &mut App,
) {
    let menu = PopupMenu::build(window, cx, move |menu, window, cx| {
        builder(menu, window, cx)
    });
    let previous = window.focused(cx);
    menu.focus_handle(cx).focus(window, cx);
    let weak = state.downgrade();
    let dismissed = window.subscribe(&menu, cx, move |menu, _: &DismissEvent, window, cx| {
        _ = weak.update(cx, |state, cx| {
            if state.menu.as_ref().is_none_or(|(open, _)| open != &menu) {
                return;
            }
            let focus = menu.focus_handle(cx);
            state.menu = None;
            state.dismissal = None;
            // A command may already have moved focus into a new dialog.
            // Only restore the prior focus if this menu still owns it.
            if let Some(previous) = state.previous.take()
                && (focus.is_focused(window) || focus.contains_focused(window, cx))
            {
                previous.focus(window, cx);
            }
            cx.notify();
        });
        window.refresh();
    });
    state.update(cx, |state, cx| {
        let at = at.unwrap_or(state.bounds.origin);
        state.menu = Some((menu, at));
        state.previous = previous;
        state.dismissal = Some(dismissed);
        cx.notify();
    });
    window.refresh();
}

impl<E: InteractiveElement + ParentElement + Styled + IntoElement + 'static> RenderOnce
    for ContextMenu<E>
{
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| State::default());
        let builder = self.builder;
        let measured = state.clone();
        let pressed = (state.clone(), builder.clone());
        let keyed = (state.clone(), builder);
        let open_menu = state.read(cx).overlay();
        let element = self.element;
        element
            .relative()
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                cx.stop_propagation();
                open(&pressed.0, &pressed.1, Some(event.position), window, cx);
            })
            .on_action(move |_: &ShowContextMenu, window, cx| {
                open(&keyed.0, &keyed.1, None, window, cx);
            })
            .child(
                canvas(
                    move |bounds, _, cx| measured.update(cx, |state, _| state.bounds = bounds),
                    |_, (), _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .children(open_menu)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Modifiers, Render, TestAppContext, actions, px};

    use super::*;
    use crate::test::TestWindowExt as _;
    use crate::theme::ActiveTheme as _;

    actions!(context_test, [Copy]);

    #[derive(Default)]
    struct Probe {
        copied: usize,
        focus: Option<FocusHandle>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let focus = self
                .focus
                .get_or_insert_with(|| cx.focus_handle().tab_stop(true))
                .clone();
            div()
                .p(px(8.))
                .size_full()
                .bg(cx.theme().ground())
                .on_action(cx.listener(|probe, _: &Copy, _, _| probe.copied += 1))
                .child(
                    div()
                        .id("note")
                        .debug_selector(|| "note".to_owned())
                        .track_focus(&focus)
                        .w(px(200.))
                        .h(px(60.))
                        .child("A note")
                        .context_menu(|menu, _, _| menu.menu("Copy", Box::new(Copy))),
                )
        }
    }

    #[gpui::test]
    fn dismissing_a_menu_preserves_focus_taken_by_its_command(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (_, mut window) = crate::test::open(cx, |_, _| Probe::default());
        let (state, next) = window.update(|window, cx| {
            let state = cx.new(|_| State::default());
            let previous = cx.focus_handle();
            let next = cx.focus_handle();
            previous.focus(window, cx);
            let builder: Builder = Rc::new(|menu, _, _| menu.menu("Copy", Box::new(Copy)));
            open(&state, &builder, None, window, cx);
            let menu = state.read(cx).menu.as_ref().expect("menu").0.clone();
            let target = next.clone();
            window.defer(cx, move |window, cx| target.focus(window, cx));
            menu.update(cx, |_, cx| cx.emit(DismissEvent));
            (state, next)
        });
        window.run_until_parked();
        window.update(|window, cx| {
            assert!(state.read(cx).menu.is_none());
            assert!(next.is_focused(window));
        });
    }

    #[gpui::test]
    fn the_right_button_and_the_menu_key_open_it(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
            super::super::init(cx);
        });
        let (probe, mut window) = crate::test::open(cx, |_, _| Probe::default());
        let note = window.debug_bounds("note").expect("drawn").center();
        window.simulate_mouse_down(note, MouseButton::Right, Modifiers::none());
        window.simulate_mouse_up(note, MouseButton::Right, Modifiers::none());
        window.run_until_parked();
        assert!(crate::test::a11y_tree(&mut window).contains("MenuItem"));
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |probe, _| probe.copied), 1);
        assert!(!crate::test::a11y_tree(&mut window).contains("MenuItem"));
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("shift-f10", cx));
        window.run_until_parked();
        assert!(crate::test::a11y_tree(&mut window).contains("MenuItem"));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(!crate::test::a11y_tree(&mut window).contains("MenuItem"));
    }
}
