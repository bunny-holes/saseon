//! Commands with the primary, outlined and ghost treatments of the web buttons.

use gpui::{
    App, ClickEvent, ElementId, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, WindowControlArea, div, prelude::FluentBuilder as _, px, svg,
};

use super::tip::with_tip;
use crate::a11y::disabled;
use crate::assets::Icon;
use crate::callback::Callback;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::theme::{Role as ColorRole, SANS, Shade, Theme};

/// How a button participates in a choice or command.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonRole {
    /// An ordinary command.
    Button,
    /// A button with a persistent pressed state.
    Toggle,
    /// One choice in a mutually exclusive group.
    Radio,
    /// A page in a tab strip.
    Tab,
    /// A checked or unchecked option.
    Check,
}

impl ButtonRole {
    fn role(self) -> Role {
        match self {
            Self::Button | Self::Toggle => Role::Button,
            Self::Radio => Role::RadioButton,
            Self::Tab => Role::Tab,
            Self::Check => Role::CheckBox,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Label {
    Visible,
    IconOnly,
}

struct Interaction {
    focus: FocusHandle,
    armed: Option<SharedString>,
}

#[derive(Clone, Copy)]
enum Kind {
    Line,
    Primary,
    Ghost,
}

/// A labelled command. Supply an action with [`Self::on_click`] to enable it.
/// Enabled buttons respond to the pointer, Enter and Space and take part in tab order.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    kind: Kind,
    icon: Option<Icon>,
    display: Label,
    tip: Option<SharedString>,
    role: ButtonRole,
    selected: Option<bool>,
    pressed: Option<bool>,
    expanded: Option<bool>,
    focus: Option<FocusHandle>,
    autofocus: bool,
    confirm: Option<SharedString>,
    danger_on_hover: bool,
    area: Option<WindowControlArea>,
    disabled: bool,
    action: Option<Callback<ClickEvent>>,
}

impl Button {
    /// An outlined button with a stable id and a visible, accessible name.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: Kind::Line,
            icon: None,
            display: Label::Visible,
            tip: None,
            role: ButtonRole::Button,
            selected: None,
            pressed: None,
            expanded: None,
            focus: None,
            autofocus: false,
            confirm: None,
            danger_on_hover: false,
            area: None,
            disabled: false,
            action: None,
        }
    }

    /// A square button. Its name is both its accessible label and its default tip.
    pub fn icon_only(id: impl Into<ElementId>, icon: Icon, name: impl Into<SharedString>) -> Self {
        let mut button = Self::new(id, name).icon(icon);
        button.display = Label::IconOnly;
        button.tip = Some(button.label.clone());
        button
    }

    /// Supply the pointer and keyboard hint independently of the accessible name.
    #[must_use]
    pub fn tip(mut self, text: impl Into<SharedString>) -> Self {
        self.tip = Some(text.into());
        self
    }

    /// Set the accessible role. The host owns group navigation and state.
    #[must_use]
    pub fn role(mut self, role: ButtonRole) -> Self {
        self.role = role;
        self
    }

    /// Highlight this choice and expose selection (checked for radio and check controls).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Expose a persistent toggle state, distinct from the transient pointer press.
    #[must_use]
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// Report whether the content this button discloses is visible.
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Share the host's focus handle, for example inside a dialog.
    #[must_use]
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Focus once when the enabled button first mounts.
    #[must_use]
    pub fn autofocus(mut self) -> Self {
        self.autofocus = true;
        self
    }

    /// Require a second activation with a visible confirmation label.
    /// Escape, clicking elsewhere or losing focus cancels. Use a distinct id per target.
    #[must_use]
    pub fn guarded(mut self, confirm: impl Into<SharedString>) -> Self {
        self.confirm = Some(confirm.into());
        self
    }

    /// Use the error treatment on hover, without assigning a native window hit area.
    #[must_use]
    pub fn danger_on_hover(mut self) -> Self {
        self.danger_on_hover = true;
        self
    }

    /// Register a platform hit area. The host supplies the action.
    #[must_use]
    pub fn window_control(mut self, area: WindowControlArea) -> Self {
        self.area = Some(area);
        self
    }

    /// Fill the button with the accent.
    #[must_use]
    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }

    /// Show the outline only on hover or keyboard focus.
    #[must_use]
    pub fn ghost(mut self) -> Self {
        self.kind = Kind::Ghost;
        self
    }

    /// Draw an icon before the label.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Dim the button and suppress focus, hover and activation even if it has an action.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Run an action once on activation.
    #[must_use]
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Box::new(action));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let id = self.id;
        let action = self.action.filter(|_| !self.disabled);
        let state = window.use_keyed_state(id.clone(), cx, |window, cx| {
            let focus = self
                .focus
                .clone()
                .unwrap_or_else(|| cx.focus_handle().tab_stop(true));
            if self.autofocus && action.is_some() {
                focus.focus(window, cx);
            }
            Interaction { focus, armed: None }
        });
        let focus = self.focus.unwrap_or_else(|| state.read(cx).focus.clone());
        let armed = state.update(cx, |state, _| {
            if self.confirm.is_none()
                || action.is_none()
                || !focus.is_focused(window)
                || state.armed.as_ref() != Some(&self.label)
            {
                state.armed = None;
            }
            state.armed.is_some()
        });
        let toggle = matches!(
            self.role,
            ButtonRole::Radio | ButtonRole::Check | ButtonRole::Toggle
        );
        let pressed = self.pressed.or(self.selected.filter(|_| toggle));
        let kind = if pressed.or(self.selected) == Some(true) {
            Kind::Primary
        } else {
            self.kind
        };
        let danger = theme.pair(ColorRole::Error, Shade::S800, Shade::S200);
        let close = self.danger_on_hover || self.area == Some(WindowControlArea::Close);
        let label = self
            .confirm
            .as_ref()
            .filter(|_| armed)
            .unwrap_or(&self.label)
            .clone();
        // GPUI draws an icon only in the colour set on the icon itself, so the icon takes the colour the label has in each
        // state: at rest, under the pointer and while pressed.
        let group = SharedString::from(format!("button-{id}"));
        let icon_color = if armed {
            theme.onplate
        } else if matches!(kind, Kind::Primary) {
            theme.onaccent
        } else {
            theme.ink
        };
        let icon_hover = if close || armed || matches!(kind, Kind::Primary) {
            theme.onplate
        } else {
            icon_color
        };
        let icon_group = group.clone();
        let icon_id = ElementId::Name(format!("{id}-icon").into());
        let selector = id.clone();
        let button = div()
            .id(id.clone())
            .debug_selector(move || selector.to_string())
            .role(self.role.role())
            .aria_label(label.clone())
            .when_some(
                self.selected.filter(|_| !toggle),
                gpui::StatefulInteractiveElement::aria_selected,
            )
            .when_some(pressed, |b, v| {
                b.aria_toggled(if v {
                    accesskit::Toggled::True
                } else {
                    accesskit::Toggled::False
                })
            })
            .when_some(
                self.expanded,
                gpui::StatefulInteractiveElement::aria_expanded,
            )
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .h(px(36.))
            .map(|b| {
                if self.display == Label::IconOnly && !armed {
                    b.w(px(36.))
                } else {
                    b.px(px(16.))
                }
            })
            .border_1()
            .font_family(SANS)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(14.))
            .line_height(px(14.))
            .whitespace_nowrap()
            .text_color(theme.ink)
            .when_some(
                if armed { Some(Icon::Warn) } else { self.icon },
                |row, icon| {
                    row.child(
                        svg()
                            .path(icon.path())
                            .id(icon_id)
                            .size(px(16.))
                            .text_color(icon_color)
                            .group_hover(icon_group.clone(), move |style| {
                                style.text_color(icon_hover)
                            })
                            .group_active(icon_group, move |style| style.text_color(theme.onplate)),
                    )
                },
            )
            .when(self.display == Label::Visible || armed, |b| b.child(label));
        let button = match kind {
            Kind::Line => button.border_color(theme.ink).bg(theme.panel),
            Kind::Primary => button
                .border_color(theme.accent)
                .bg(theme.accent)
                .text_color(theme.onaccent),
            Kind::Ghost => button.border_color(theme.panel.opacity(0.)),
        };
        #[cfg(feature = "test-support")]
        let trace_id = id.clone();
        #[cfg(feature = "test-support")]
        let button =
            crate::testing::ControlTrace::watch(button, id.to_string(), Some(focus.clone()), cx);
        let Some(action) = action else {
            return disabled(button.opacity(0.45)).into_any_element();
        };
        let keyboard = focus_visible(&focus, window);
        let button = button.when(keyboard, |b| {
            b.relative()
                .child(focus_ring(Cut::bottom_right(0.), theme.ink))
        });
        let button = if let Some(text) = self.tip.filter(|_| !armed) {
            with_tip(button, id, text, keyboard, window, cx)
        } else {
            button
        };
        button
            .group(group)
            .track_focus(&focus)
            .when_some(self.area, gpui::InteractiveElement::window_control_area)
            .when(armed, |b| {
                let outside = state.clone();
                let escape = state.clone();
                b.bg(danger)
                    .border_color(danger)
                    .text_color(theme.onplate)
                    .on_mouse_down_out(move |_, _, cx| {
                        outside.update(cx, |s, cx| {
                            s.armed = None;
                            cx.notify();
                        });
                    })
                    .on_key_down(move |event, _, cx| {
                        if event.keystroke.key == "escape" {
                            escape.update(cx, |s, cx| {
                                s.armed = None;
                                cx.notify();
                            });
                            cx.stop_propagation();
                        }
                    })
            })
            .tab_stop(true)
            .cursor_pointer()
            .hover(move |style| {
                if close || armed {
                    style
                        .bg(danger)
                        .text_color(theme.onplate)
                        .border_color(theme.ink)
                } else {
                    match kind {
                        Kind::Line => style.bg(theme.panel2),
                        Kind::Ghost => style.border_color(theme.ink),
                        Kind::Primary => style
                            .bg(theme.hover(theme.plate))
                            .border_color(theme.ink)
                            .text_color(theme.onplate),
                    }
                }
            })
            .focus_visible(|style| style.underline().border_color(theme.ink))
            .active(|style| {
                style
                    .bg(theme.plate)
                    .border_color(theme.plate)
                    .text_color(theme.onplate)
            })
            .on_click(move |event, window, cx| {
                if self.confirm.is_some() {
                    if event.click_count() > 1 {
                        return;
                    }
                    focus.focus(window, cx);
                    let confirmed = state.update(cx, |s, cx| {
                        cx.notify();
                        if armed && s.armed.take().is_some() {
                            true
                        } else {
                            s.armed = Some(self.label.clone());
                            false
                        }
                    });
                    if !confirmed {
                        return;
                    }
                }
                #[cfg(feature = "test-support")]
                crate::testing::ControlTrace::activated(&trace_id, window, cx);
                action(event, window, cx);
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Assets;
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};
    use gpui::{
        AppContext as _, Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
        PlatformInput, Render, TestAppContext, VisualTestContext, point, size,
    };

    #[derive(Default)]
    struct Probe(usize);

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let count = || cx.listener(|this, _: &ClickEvent, _, _| this.0 += 1);
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(4.))
                .child(Button::new("primary", "Apply").primary().on_click(count()))
                .child(Button::new("line", "Edit").on_click(count()))
                .child(
                    Button::new("ghost", "Undo")
                        .ghost()
                        .icon(Icon::Undo)
                        .on_click(count()),
                )
                .child(
                    Button::new("disabled", "Locked")
                        .disabled(true)
                        .on_click(count()),
                )
        }
    }

    #[gpui::test]
    fn only_enabled_buttons_activate(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (probe, cx) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        let ids = ["primary", "line", "ghost", "disabled"];
        for (step, id) in ids.iter().enumerate() {
            let at = window
                .debug_bounds(id)
                .expect("each button is drawn")
                .center();
            window.simulate_mouse_move(at, None, Modifiers::none());
            insta::assert_snapshot!(
                format!("structure_{id}"),
                format!(
                    "{}\n{}",
                    testing::a11y_tree(&mut window),
                    testing::boxes(&mut window, &ids)
                )
            );
            window.simulate_click(at, Modifiers::none());
            assert_eq!(
                probe.read_with(&window, |probe, _| probe.0),
                (step + 1).min(3)
            );
        }
        window.update(Window::focus_next);
        window.run_until_parked();
        for key in ["enter", "space"] {
            // GPUI's keystroke helper simulates only key-down. Activation happens on release.
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                window.dispatch_event(
                    PlatformInput::KeyUp(gpui::KeyUpEvent {
                        keystroke: gpui::Keystroke::parse(key)
                            .expect("Enter and Space are key names"),
                    }),
                    cx,
                );
            });
        }
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 5);
    }

    #[derive(Default)]
    struct GuardProbe {
        count: usize,
        disabled: bool,
    }

    impl Render for GuardProbe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .child(
                    Button::new("remove", "Remove")
                        .guarded("Confirm")
                        .disabled(self.disabled)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.count += 1;
                            cx.notify();
                        })),
                )
                .child(
                    Button::icon_only("close", Icon::Close, "Close")
                        .ghost()
                        .window_control(WindowControlArea::Close)
                        .on_click(|_, _, _| {}),
                )
        }
    }

    #[gpui::test]
    fn guard_requires_a_separate_activation_and_cancels_on_blur_or_disable(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (view, window) = cx.add_window_view(|_, _| GuardProbe::default());
        window.run_until_parked();
        let position = point(px(18.), px(18.));
        let activate = |window: &mut VisualTestContext| {
            window.simulate_click(position, Modifiers::none());
            window.run_until_parked();
        };
        activate(window);
        assert!(testing::a11y_tree(window).contains("Confirm"));
        window.simulate_event(MouseDownEvent {
            position,
            button: MouseButton::Left,
            click_count: 2,
            ..Default::default()
        });
        window.simulate_event(gpui::MouseUpEvent {
            position,
            button: MouseButton::Left,
            click_count: 2,
            ..Default::default()
        });
        assert_eq!(view.read_with(window, |v, _| v.count), 0);
        window.update(Window::focus_next);
        window.run_until_parked();
        assert!(!testing::a11y_tree(window).contains("Confirm"));
        activate(window);
        for disabled in [true, false] {
            view.update_in(window, |view, _, cx| {
                view.disabled = disabled;
                cx.notify();
            });
            window.run_until_parked();
        }
        activate(window);
        assert_eq!(view.read_with(window, |v, _| v.count), 0);
        activate(window);
        assert_eq!(view.read_with(window, |v, _| v.count), 1);
    }

    #[test]
    fn armed_and_close_hover_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(160.), px(100.)),
                |_, cx| cx.new(|_| GuardProbe::default()),
                |window, cx| {
                    let position = point(px(15.), px(15.));
                    window.dispatch_event(
                        PlatformInput::MouseDown(MouseDownEvent {
                            position,
                            button: MouseButton::Left,
                            click_count: 1,
                            ..Default::default()
                        }),
                        cx,
                    );
                    window.dispatch_event(
                        PlatformInput::MouseUp(gpui::MouseUpEvent {
                            position,
                            button: MouseButton::Left,
                            click_count: 1,
                            ..Default::default()
                        }),
                        cx,
                    );
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(18.), px(62.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("guard_{name}"), frame);
        }
    }

    #[test]
    fn button_states_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let mut frames = String::new();
            for (state, y) in [
                ("idle", 170.),
                ("primary", 15.),
                ("line", 55.),
                ("ghost", 95.),
                ("disabled", 135.),
                ("pressed", 15.),
            ] {
                let frame = scene.draw_after(
                    size(px(140.), px(180.)),
                    |_, cx| cx.new(|_| Probe::default()),
                    |window, cx| {
                        let position = point(px(10.), px(y));
                        window.dispatch_event(
                            PlatformInput::MouseMove(MouseMoveEvent {
                                position,
                                ..Default::default()
                            }),
                            cx,
                        );
                        if state == "pressed" {
                            window.dispatch_event(
                                PlatformInput::MouseDown(MouseDownEvent {
                                    position,
                                    button: MouseButton::Left,
                                    ..Default::default()
                                }),
                                cx,
                            );
                        }
                    },
                );
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_{name}"), frames);
        }
    }
}
