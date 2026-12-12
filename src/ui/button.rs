//! Commands with the primary, outlined and ghost treatments of the web buttons.

use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, svg,
};

use crate::a11y::disabled;
use crate::assets::Icon;
use crate::callback::Callback;
use crate::theme::{SANS, Theme};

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
            disabled: false,
            action: None,
        }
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
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let kind = self.kind;
        let id = self.id;
        let button = div()
            .id(id.clone())
            .debug_selector(move || id.to_string())
            .role(Role::Button)
            .aria_label(self.label.clone())
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .h(px(36.))
            .px(px(16.))
            .border_1()
            .font_family(SANS)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(14.))
            .line_height(px(14.))
            .whitespace_nowrap()
            .text_color(theme.ink)
            .when_some(self.icon, |row, icon| {
                row.child(svg().size(px(16.)).path(icon.path()))
            })
            .child(self.label);
        let button = match kind {
            Kind::Line => button.border_color(theme.ink).bg(theme.panel),
            Kind::Primary => button
                .border_color(theme.accent)
                .bg(theme.accent)
                .text_color(theme.onaccent),
            Kind::Ghost => button.border_color(theme.panel.opacity(0.)),
        };
        let Some(action) = self.action.filter(|_| !self.disabled) else {
            return disabled(button.opacity(0.45)).into_any_element();
        };
        button
            .focusable()
            .tab_stop(true)
            .cursor_pointer()
            .hover(move |style| match kind {
                Kind::Line => style.bg(theme.panel2),
                Kind::Ghost => style.border_color(theme.ink),
                Kind::Primary => style
                    .bg(theme.hover(theme.plate))
                    .border_color(theme.ink)
                    .text_color(theme.onplate),
            })
            .focus_visible(|style| style.underline().border_color(theme.ink))
            .active(|style| {
                style
                    .bg(theme.plate)
                    .border_color(theme.plate)
                    .text_color(theme.onplate)
            })
            .on_click(action)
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
