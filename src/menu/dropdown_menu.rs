//! A menu that opens from a button.

use std::rc::Rc;

use gpui::{
    Anchor, App, Context, DismissEvent, ElementId, Entity, Focusable as _, IntoElement, RenderOnce,
    SharedString, Window,
};

use super::PopupMenu;
use crate::Selectable;
use crate::button::Button;
use crate::popover::Popover;

type Builder = Rc<dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu>;

mod sealed {
    /// What can open a menu: a control with a stable id.
    pub trait Trigger {
        fn trigger_id(&self) -> gpui::ElementId;
    }

    impl Trigger for crate::button::Button {
        fn trigger_id(&self) -> gpui::ElementId {
            self.id()
        }
    }

    impl Trigger for crate::input::InputGroupButton {
        fn trigger_id(&self) -> gpui::ElementId {
            self.id()
        }
    }

    #[cfg(feature = "parts")]
    impl Trigger for crate::sidebar::SidebarHeader {
        fn trigger_id(&self) -> gpui::ElementId {
            "sidebar-header".into()
        }
    }

    #[cfg(feature = "parts")]
    impl Trigger for crate::sidebar::SidebarFooter {
        fn trigger_id(&self) -> gpui::ElementId {
            "sidebar-footer".into()
        }
    }
}

/// GPUI Kit's `DropdownMenu`: a control, a [`Button`] for one, that opens a [`PopupMenu`] under it. The menu is made by
/// the builder each time it opens, so it shows what is true then; the focus goes into it and comes back to the button as
/// it closes.
///
/// ```
/// use saseon::{IntoElement, actions};
/// use saseon::button::Button;
/// use saseon::menu::DropdownMenu as _;
///
/// actions!(app, [Rename, Remove]);
///
/// # fn view() -> impl IntoElement {
/// Button::new("more").label("More")
///     .dropdown_menu(|menu, _, _| menu.menu("Rename", Box::new(Rename)).separator().menu("Remove", Box::new(Remove)))
/// # }
/// ```
pub trait DropdownMenu: sealed::Trigger + Selectable + IntoElement + Sized + 'static {
    /// Open a menu made by `f` under the control's left edge.
    fn dropdown_menu(
        self,
        f: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> DropdownMenuPopover<Self> {
        self.dropdown_menu_with_anchor(Anchor::TopLeft, f)
    }

    /// Open a menu made by `f` with its `anchor` corner at the control.
    fn dropdown_menu_with_anchor(
        self,
        anchor: impl Into<Anchor>,
        f: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> DropdownMenuPopover<Self> {
        DropdownMenuPopover {
            id: SharedString::from(format!("dropdown-menu:{}", self.trigger_id())).into(),
            anchor: anchor.into(),
            trigger: self,
            builder: Rc::new(f),
            on_open_change: None,
            trigger_style: None,
        }
    }
}

impl DropdownMenu for Button {}

/// A button in an input group's addon opens a menu as a button does, as GPUI Kit's.
impl DropdownMenu for crate::input::InputGroupButton {}

/// A sidebar's header opens a menu, such as a switcher, as GPUI Kit's.
#[cfg(feature = "parts")]
impl DropdownMenu for crate::sidebar::SidebarHeader {}

/// A sidebar's footer opens a menu, such as the account's, as GPUI Kit's.
#[cfg(feature = "parts")]
impl DropdownMenu for crate::sidebar::SidebarFooter {}

/// What hears the box open and close.
type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A control and the menu it opens, which [`DropdownMenu`] makes.
#[derive(IntoElement)]
pub struct DropdownMenuPopover<T: Selectable + IntoElement + 'static> {
    id: ElementId,
    anchor: Anchor,
    trigger: T,
    builder: Builder,
    on_open_change: Option<OpenChange>,
    trigger_style: Option<Box<gpui::StyleRefinement>>,
}

impl<T: Selectable + IntoElement + 'static> DropdownMenuPopover<T> {
    /// Refine the size and layout of the trigger's container.
    #[must_use]
    pub fn trigger_style(mut self, style: gpui::StyleRefinement) -> Self {
        self.trigger_style = Some(Box::new(style));
        self
    }

    /// The corner of the menu that stands at the control.
    #[must_use]
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// Run `change` with whether the menu is open, when it opens or closes.
    #[must_use]
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }
}

/// The menu while it is open, made once each time it opens.
#[derive(Default)]
struct Open {
    menu: Option<Entity<PopupMenu>>,
}

impl<T: Selectable + IntoElement + 'static> RenderOnce for DropdownMenuPopover<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let builder = self.builder;
        let open = window.use_keyed_state(self.id.clone(), cx, |_, _| Open::default());
        let closed = open.clone();
        let on_open_change = self.on_open_change;
        let popover = Popover::new(SharedString::from(format!("popover:{}", self.id)));
        let popover = match self.trigger_style {
            Some(style) => popover.trigger_style(*style),
            None => popover,
        };
        popover
            .appearance(false)
            .overlay_closable(false)
            .anchor(self.anchor)
            .trigger(self.trigger)
            .on_open_change(move |is_open, window, cx| {
                if !*is_open {
                    closed.update(cx, |open, _| open.menu = None);
                }
                if let Some(change) = &on_open_change {
                    change(is_open, window, cx);
                }
            })
            .content(move |_, window, cx| {
                if let Some(menu) = open.read(cx).menu.clone() {
                    return menu;
                }
                let builder = builder.clone();
                let menu = PopupMenu::build(window, cx, move |menu, window, cx| {
                    let mut menu = builder(menu, window, cx);
                    menu.reveal_checked();
                    menu
                });
                open.update(cx, |open, _| open.menu = Some(menu.clone()));
                menu.focus_handle(cx).focus(window, cx);
                // Weak handles: the subscription lives as long as the menu, which the state holds.
                let popover = cx.entity().downgrade();
                let state = open.downgrade();
                window
                    .subscribe(&menu, cx, move |_, _: &DismissEvent, window, cx| {
                        _ = state.update(cx, |open, _| open.menu = None);
                        if let Some(popover) = popover.upgrade() {
                            popover.update(cx, |popover, cx| popover.dismiss(window, cx));
                        }
                    })
                    .detach();
                menu
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        InteractiveElement as _, Modifiers, ParentElement as _, Render, Styled as _,
        TestAppContext, actions, div, px,
    };

    use super::*;
    use crate::test::TestWindowExt as _;
    use crate::theme::ActiveTheme as _;

    actions!(dropdown_test, [Rename, Remove]);

    #[derive(Default)]
    struct Probe {
        renamed: usize,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .size_full()
                .flex()
                .items_start()
                .bg(cx.theme().ground())
                .on_action(cx.listener(|probe, _: &Rename, _, _| probe.renamed += 1))
                .child(
                    Button::new("more")
                        .label("More")
                        .dropdown_menu(|menu, _, _| {
                            menu.menu("Rename", Box::new(Rename))
                                .separator()
                                .menu("Remove", Box::new(Remove))
                        }),
                )
        }
    }

    #[gpui::test]
    fn the_button_opens_it_and_a_command_runs_where_it_was_opened(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, |_, _| Probe::default());
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        let tree = crate::test::a11y_tree(&mut window);
        assert!(tree.contains("Menu"), "{tree}");
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |probe, _| probe.renamed), 1);
        let tree = crate::test::a11y_tree(&mut window);
        assert!(!tree.contains("MenuItem"), "closed:\n{tree}");
        assert!(
            tree.contains("focused"),
            "the button has the focus again:\n{tree}"
        );
        // The pointer opens it again, and a press outside closes it.
        let more = window.debug_bounds("more").expect("drawn").center();
        window.simulate_click(more, Modifiers::none());
        window.run_until_parked();
        assert!(crate::test::a11y_tree(&mut window).contains("MenuItem"));
        window.simulate_click(gpui::point(px(600.), px(400.)), Modifiers::none());
        window.run_until_parked();
        assert!(!crate::test::a11y_tree(&mut window).contains("MenuItem"));
    }
}
