//! A menu the system draws, as GPUI Kit's `native_menu`: popped up at a point, it can reach past the window's edge, which
//! a [`PopupMenu`] drawn in the window cannot. Each command sends a GPUI action to what has the focus, as the menu bar
//! and the keys do, so a menu the app already has ([`saseon::Menu`](crate::Menu)) is one too.
//!
//! macOS draws it with `AppKit` and Windows with Win32 (`saseon_core::native_menu`). Elsewhere, and in a test window,
//! saseon draws it as a [`PopupMenu`] at the point, inside the window; a submenu there is its name over its commands.

use gpui::{
    Action, App, Context, DismissEvent, Entity, Focusable as _, IntoElement, ParentElement as _,
    Pixels, Point, Render, SharedString, Subscription, Window, anchored, deferred, div, px,
};
use saseon_core::native_menu::{self, Entry};
use saseon_kit::window_layers::WindowStates;

use crate::icon::Icon;
use crate::menu::{PopupMenu, PopupMenuItem};

/// A row of a [`NativeMenu`].
enum Row {
    Separator,
    Item {
        label: SharedString,
        disabled: bool,
        checked: bool,
        icon: Option<Box<Icon>>,
        action: Option<Box<dyn Action>>,
    },
    Submenu {
        label: SharedString,
        disabled: bool,
        rows: Vec<Row>,
    },
}

/// A menu the system draws, built with GPUI Kit's builders and shown with [`Self::show`].
#[derive(Default)]
pub struct NativeMenu {
    rows: Vec<Row>,
}

impl NativeMenu {
    /// An empty menu.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A command that sends `action`.
    #[must_use]
    pub fn menu(self, label: impl Into<SharedString>, action: Box<dyn Action>) -> Self {
        self.item(label, false, false, None, action)
    }

    /// A command that sends `action`, greyed while `disabled`.
    #[must_use]
    pub fn menu_with_disabled(
        self,
        label: impl Into<SharedString>,
        disabled: bool,
        action: Box<dyn Action>,
    ) -> Self {
        self.item(label, disabled, false, None, action)
    }

    /// A command that sends `action`, with a check while `checked`.
    #[must_use]
    pub fn menu_with_check(
        self,
        label: impl Into<SharedString>,
        checked: bool,
        action: Box<dyn Action>,
    ) -> Self {
        self.item(label, false, checked, None, action)
    }

    /// A command that sends `action`, with `icon` beside its words: an [`IconName`](crate::IconName), an app's glyph
    /// or an [`Icon`] with its own SVG ([`Icon::data`]). macOS tints it as the words; Windows draws no icon.
    #[must_use]
    pub fn menu_with_icon(
        self,
        label: impl Into<SharedString>,
        icon: impl Into<Icon>,
        action: Box<dyn Action>,
    ) -> Self {
        self.item(label, false, false, Some(icon.into()), action)
    }

    /// A command with an icon, greyed while `disabled`.
    #[must_use]
    pub fn menu_with_icon_disabled(
        self,
        label: impl Into<SharedString>,
        icon: impl Into<Icon>,
        disabled: bool,
        action: Box<dyn Action>,
    ) -> Self {
        self.item(label, disabled, false, Some(icon.into()), action)
    }

    /// [`Self::menu_with_icon_disabled`] with its arguments in [`PopupMenu`]'s order, as GPUI Kit has it.
    #[must_use]
    pub fn menu_with_icon_and_disabled(
        self,
        label: impl Into<SharedString>,
        icon: impl Into<Icon>,
        action: Box<dyn Action>,
        disabled: bool,
    ) -> Self {
        self.menu_with_icon_disabled(label, icon, disabled, action)
    }

    fn item(
        mut self,
        label: impl Into<SharedString>,
        disabled: bool,
        checked: bool,
        icon: Option<Icon>,
        action: Box<dyn Action>,
    ) -> Self {
        self.rows.push(Row::Item {
            label: label.into(),
            disabled,
            checked,
            icon: icon.map(Box::new),
            action: Some(action),
        });
        self
    }

    /// A line between groups.
    #[must_use]
    pub fn separator(mut self) -> Self {
        self.rows.push(Row::Separator);
        self
    }

    /// A row that opens `submenu`.
    #[must_use]
    pub fn submenu(mut self, label: impl Into<SharedString>, submenu: NativeMenu) -> Self {
        self.rows.push(Row::Submenu {
            label: label.into(),
            disabled: false,
            rows: submenu.rows,
        });
        self
    }

    /// Whether it has no rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Pops it up at `position`, in the window from its top left, without waiting: once a command is chosen, its action
    /// goes to what has the focus.
    pub fn show(self, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        if self.rows.is_empty() {
            return;
        }
        let mut actions = Vec::new();
        let entries = entries(&self.rows, &mut actions, cx);
        if !native_menu::pop_up(entries, position, window, cx, move |chosen, window, cx| {
            if let Some(Some(action)) = actions.get(chosen) {
                window.dispatch_action(action.boxed_clone(), cx);
            }
        }) {
            Fallback::show(self.rows, position, window, cx);
        }
    }
}

/// The system's rows, each command's action kept at its count (a greyed one has none).
fn entries(rows: &[Row], actions: &mut Vec<Option<Box<dyn Action>>>, cx: &App) -> Vec<Entry> {
    rows.iter()
        .map(|row| match row {
            Row::Separator => Entry::Separator,
            Row::Item {
                label,
                disabled,
                checked,
                icon,
                action,
            } => {
                actions.push(
                    action
                        .as_ref()
                        .filter(|_| !disabled)
                        .map(|action| action.boxed_clone()),
                );
                let image = icon.as_ref().and_then(|icon| match icon.source() {
                    Ok(bytes) => Some(bytes.to_vec()),
                    Err(path) if path.is_empty() => None,
                    Err(path) => cx
                        .asset_source()
                        .load(path)
                        .ok()
                        .flatten()
                        .map(std::borrow::Cow::into_owned),
                });
                Entry::item(
                    label.to_string(),
                    action.is_some() && !disabled,
                    *checked,
                    image,
                )
            }
            Row::Submenu {
                label,
                disabled,
                rows,
            } => Entry::submenu(label.to_string(), !disabled, entries(rows, actions, cx)),
        })
        .collect()
}

/// An input's items go in it, as in GPUI Kit, where `default_context_menu` takes Kit's `NativeMenu`.
impl saseon_kit::input::ContextMenuItems for NativeMenu {
    fn menu(self, label: impl Into<SharedString>, action: Box<dyn Action>) -> Self {
        NativeMenu::menu(self, label, action)
    }

    fn menu_with_disabled(
        self,
        label: impl Into<SharedString>,
        disabled: bool,
        action: Box<dyn Action>,
    ) -> Self {
        NativeMenu::menu_with_disabled(self, label, disabled, action)
    }

    fn separator(self) -> Self {
        NativeMenu::separator(self)
    }
}

/// A menu the app already has, its commands, lines and submenus; the system's own menus (the Services of macOS) are
/// left out, as GPUI Kit does.
impl From<gpui::Menu> for NativeMenu {
    fn from(menu: gpui::Menu) -> Self {
        let mut native = Self::new();
        for item in menu.items {
            match item {
                gpui::MenuItem::Separator => native.rows.push(Row::Separator),
                gpui::MenuItem::Action {
                    name,
                    action,
                    checked,
                    disabled,
                    ..
                } => native.rows.push(Row::Item {
                    label: name,
                    disabled,
                    checked,
                    icon: None,
                    action: Some(action),
                }),
                gpui::MenuItem::Submenu(submenu) => native.rows.push(Row::Submenu {
                    label: submenu.name.clone(),
                    disabled: submenu.disabled,
                    rows: Self::from(submenu).rows,
                }),
                gpui::MenuItem::SystemMenu(_) => {}
            }
        }
        native
    }
}

/// Registers the drawn menu with the behaviour layer's root, for the windows where the system draws none.
pub(crate) fn init(cx: &mut App) {
    gpui_base::Root::register_plugin::<Fallback>(cx, Fallback::new);
}

/// The menu saseon draws where the system draws none: a [`PopupMenu`] at the point, over the window.
pub(crate) struct Fallback {
    open: Option<(Entity<PopupMenu>, Point<Pixels>, Subscription)>,
    _release: Subscription,
}

impl Fallback {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let window_id = window.window_handle().window_id();
        WindowStates::insert(window_id, cx.entity().downgrade(), cx);
        Self {
            open: None,
            _release: cx.on_release(move |_, cx| WindowStates::<Self>::remove(window_id, cx)),
        }
    }

    fn show(rows: Vec<Row>, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        let Some(host) = WindowStates::<Self>::get(window, cx) else {
            return;
        };
        let context = window.focused(cx);
        let menu = PopupMenu::build(window, cx, move |menu, _, _| {
            let menu = match context {
                Some(context) => menu.action_context(context),
                None => menu,
            };
            fill(menu, rows)
        });
        // Focused once the event that opened it is done with: a press would give the focus to what it landed on after.
        let focus = menu.focus_handle(cx);
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        host.update(cx, |host, cx| {
            let closed = cx.subscribe(&menu, |host: &mut Self, _, _: &DismissEvent, cx| {
                host.open = None;
                cx.notify();
            });
            host.open = Some((menu, position, closed));
            cx.notify();
        });
    }
}

/// The rows as a [`PopupMenu`]'s: a submenu is its name over its commands.
fn fill(menu: PopupMenu, rows: Vec<Row>) -> PopupMenu {
    rows.into_iter().fold(menu, |menu, row| match row {
        Row::Separator => menu.separator(),
        Row::Item {
            label,
            disabled,
            checked,
            icon,
            action: Some(action),
        } => {
            let item = PopupMenuItem::new(label).action(action).disabled(disabled);
            let item = if checked { item.checked(true) } else { item };
            let item = match icon.as_deref().map(Icon::source) {
                Some(Err(path)) if !path.is_empty() => item.icon(path.clone()),
                _ => item,
            };
            menu.item(item)
        }
        Row::Item { action: None, .. } => menu,
        Row::Submenu { label, rows, .. } => fill(menu.label(label), rows),
    })
}

impl Render for Fallback {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut layer = div();
        if let Some((menu, position, _)) = &self.open {
            layer = layer.child(
                deferred(
                    anchored()
                        .position(*position)
                        .snap_to_window_with_margin(px(8.))
                        .child(menu.clone()),
                )
                .with_priority(gpui_base::POPUP_PRIORITY),
            );
        }
        layer
    }
}

impl gpui_base::RootPlugin for Fallback {
    fn has_open_layers(&self, _: &App) -> bool {
        self.open.is_some()
    }
}

/// What a menu drawn in place of the system's keeps: its focus, for the tests.
#[cfg(test)]
impl Fallback {
    fn focus(&self, cx: &App) -> Option<gpui::FocusHandle> {
        self.open.as_ref().map(|(menu, ..)| menu.focus_handle(cx))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        Context, InteractiveElement as _, MouseButton, Render, Styled as _, TestAppContext,
        actions, point,
    };
    use saseon_kit::test::TestWindowExt as _;

    use super::*;
    use crate::IconName;
    use crate::theme::{ActiveTheme as _, Scheme, ThemeMode};

    actions!(native_menu_test, [Cut, Copy, Wrap, Recent]);

    /// A place that pops the menu up where it is pressed with the right button, and counts the commands it is sent.
    struct Probe {
        focus: gpui::FocusHandle,
        sent: Vec<&'static str>,
    }

    impl Probe {
        fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                focus: cx.focus_handle(),
                sent: Vec::new(),
            }
        }
    }

    fn menu() -> NativeMenu {
        NativeMenu::new()
            .menu("Cut", Box::new(Cut))
            .menu_with_icon("Copy", IconName::Copy, Box::new(Copy))
            .menu_with_disabled("Paste", true, Box::new(Copy))
            .separator()
            .menu_with_check("Word Wrap", true, Box::new(Wrap))
            .submenu(
                "Open Recent",
                NativeMenu::new().menu("project-a", Box::new(Recent)),
            )
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .track_focus(&self.focus)
                .size_full()
                .bg(cx.theme().ground())
                .on_action(cx.listener(|probe, _: &Cut, _, _| probe.sent.push("cut")))
                .on_action(cx.listener(|probe, _: &Copy, _, _| probe.sent.push("copy")))
                .on_action(cx.listener(|probe, _: &Wrap, _, _| probe.sent.push("wrap")))
                .on_action(cx.listener(|probe, _: &Recent, _, _| probe.sent.push("recent")))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(|probe, event: &gpui::MouseDownEvent, window, cx| {
                        probe.focus.focus(window, cx);
                        menu().show(event.position, window, cx);
                    }),
                )
        }
    }

    #[gpui::test]
    fn where_the_system_draws_none_saseon_draws_it(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(480.), px(360.)));
        window.run_until_parked();
        window.simulate_mouse_down(
            point(px(40.), px(40.)),
            MouseButton::Right,
            gpui::Modifiers::none(),
        );
        window.run_until_parked();
        insta::assert_snapshot!("fallback", crate::test::a11y_tree(&mut window));
        let open = window.update(|window, cx| {
            WindowStates::<Fallback>::get(window, cx).and_then(|host| host.read(cx).focus(cx))
        });
        assert!(open.is_some());
        let focused =
            window.update(|window, _| open.as_ref().map(|focus| focus.is_focused(window)));
        assert_eq!(focused, Some(true));
        // The first command is the one the arrows come to first; Enter sends it.
        for key in ["down", "enter"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        assert_eq!(
            probe.read_with(&window, |probe, _| probe.sent.clone()),
            ["cut"]
        );
    }

    /// An input, which opens its own menu at a right press.
    struct Field {
        state: Entity<crate::input::InputState>,
    }

    impl Render for Field {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(16.))
                .bg(cx.theme().ground())
                .child(crate::input::Input::new(&self.state))
        }
    }

    #[gpui::test]
    fn a_right_press_on_an_input_opens_its_menu(cx: &mut TestAppContext) {
        use gpui::AppContext as _;
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, mut window) = crate::test::open(cx, |window, cx| Field {
            state: cx.new(|cx| crate::input::InputState::new(window, cx).default_value("words")),
        });
        window.simulate_resize(gpui::size(px(480.), px(360.)));
        window.run_until_parked();
        window.simulate_mouse_down(
            point(px(40.), px(32.)),
            MouseButton::Right,
            gpui::Modifiers::none(),
        );
        window.simulate_mouse_up(
            point(px(40.), px(32.)),
            MouseButton::Right,
            gpui::Modifiers::none(),
        );
        window.run_until_parked();
        insta::assert_snapshot!("input", crate::test::a11y_tree(&mut window));
    }

    #[test]
    fn a_menu_of_the_app_keeps_its_rows() {
        let menu = NativeMenu::from(gpui::Menu::new("Edit").items([
            gpui::MenuItem::action("Copy", Copy),
            gpui::MenuItem::separator(),
            gpui::MenuItem::submenu(
                gpui::Menu::new("Share").items([gpui::MenuItem::action("Mail", Cut)]),
            ),
        ]));
        let mut actions = Vec::new();
        let entries =
            gpui::TestAppContext::single().update(|cx| entries(&menu.rows, &mut actions, cx));
        assert_eq!(
            entries,
            [
                Entry::item("Copy", true, false, None),
                Entry::Separator,
                Entry::submenu("Share", true, vec![Entry::item("Mail", true, false, None)]),
            ]
        );
        assert_eq!(actions.len(), 2);
    }
}
