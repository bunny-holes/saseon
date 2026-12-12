//! A window's title strip, including the space between its controls.

use gpui::{
    App, Div, InteractiveElement as _, MouseExitEvent, MouseMoveEvent, ParentElement as _,
    PlatformInput, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::theme::Theme;

/// A full-width row that changes fill as one when the pointer enters it.
/// Add the title and controls as children. The host owns window dragging and the
/// space for any native buttons, so the strip never takes their clicks.
pub fn title_bar(theme: Theme) -> Div {
    TitleBar::new(theme).build()
}

/// A configurable title strip. Only the background changes opacity.
pub struct TitleBar {
    theme: Theme,
    rule: bool,
    opacity: f32,
}

impl TitleBar {
    /// An opaque strip without a bottom border.
    pub fn new(theme: Theme) -> Self {
        Self {
            theme,
            rule: false,
            opacity: 1.,
        }
    }

    /// Show a one-pixel rule along the lower edge.
    #[must_use]
    pub fn rule(mut self, visible: bool) -> Self {
        self.rule = visible;
        self
    }

    /// Set the fill opacity for both idle and hover. Check text contrast against the host's backdrop.
    #[must_use]
    pub fn surface_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0., 1.);
        self
    }

    /// The row to populate with your title, status and controls.
    pub fn build(self) -> Div {
        let theme = self.theme;
        // GPUI's group listener compares the current hit with the last paint, even
        // if the pointer was already over the strip when the window first appeared.
        let surface = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(theme.panel.opacity(self.opacity))
            .group_hover("saseon-title-strip", |style| {
                style.bg(theme.panel2.opacity(self.opacity))
            });
        div()
            .relative()
            .group("saseon-title-strip")
            .on_mouse_exit(leave_window)
            .w_full()
            .flex_none()
            .flex()
            .items_center()
            .child(surface)
            .text_color(theme.ink)
            .when(self.rule, |bar| bar.border_b_1().border_color(theme.hair))
    }
}

// GPUI 0.3 keeps the last in-window point on MouseExited. Its hover listeners
// only react to MouseMove. Finish that transition locally after exit dispatch,
// when GPUI has put the window's listeners back. Never move the system cursor.
fn leave_window(event: &MouseExitEvent, window: &mut Window, cx: &mut App) {
    if event.pressed_button.is_some() || cx.has_active_drag() || window.captured_hitbox().is_some()
    {
        return;
    }
    let last = window.mouse_position();
    let mut position = event.position;
    let size = window.viewport_size();
    // Some platforms report the exact edge or even the last point inside.
    if position.x >= px(0.)
        && position.y >= px(0.)
        && position.x <= size.width
        && position.y <= size.height
    {
        position.y = px(-1.);
    }
    let modifiers = event.modifiers;
    window.defer(cx, move |window, cx| {
        if window.mouse_position() == last {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    modifiers,
                    pressed_button: None,
                }),
                cx,
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, IntoElement, Render, TestAppContext, VisualTestContext, point,
        size,
    };

    use super::*;
    use crate::a11y::static_text;
    use crate::assets::Assets;
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            title_bar(*cx.global::<Theme>())
                .debug_selector(|| "bar".into())
                .h(px(40.))
                .justify_center()
                .child(static_text("name", "Example", div().child("Example")))
        }
    }

    #[gpui::test]
    fn hovering_preserves_the_label_and_bounds(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (_, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(200.), px(80.)));
        for (state, y) in [("idle", 60.), ("hover", 20.), ("leave", 60.)] {
            window.simulate_mouse_move(point(px(100.), px(y)), None, gpui::Modifiers::none());
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{state}"),
                format!(
                    "{}\n{}",
                    testing::a11y_tree(&mut window),
                    testing::boxes(&mut window, &["bar"])
                )
            );
        }
    }

    #[test]
    fn the_whole_strip_changes_fill_and_changes_back() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let mut scene = SceneTest::new(Assets);
            scene.app().update(|cx| cx.set_global(theme));
            let mut frames = String::new();
            for (state, x, y) in [
                ("idle", 5., 60.),
                ("edge", 5., 20.),
                ("label", 100., 20.),
                ("leave", 100., 60.),
            ] {
                let frame = scene.draw_after(
                    size(px(200.), px(80.)),
                    |_, cx| cx.new(|_| Probe),
                    |window, cx| {
                        window.dispatch_event(
                            PlatformInput::MouseMove(MouseMoveEvent {
                                position: point(px(x), px(y)),
                                ..Default::default()
                            }),
                            cx,
                        );
                    },
                );
                let fill = if y < 40. { theme.panel2 } else { theme.panel };
                assert!(frame.contains(&testing::hex(fill)), "{state}: {frame}");
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_{name}"), frames);
        }
    }
}
