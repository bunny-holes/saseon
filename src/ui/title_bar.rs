//! A window's title strip, including the space between its controls.

use gpui::{Div, InteractiveElement as _, Styled as _, div};

use crate::theme::Theme;

/// A full-width row that changes fill as one when the pointer enters it.
/// Add the title and controls as children. The host owns window dragging and the
/// space for any native buttons, so the strip never takes their clicks.
pub fn title_bar(theme: Theme) -> Div {
    div()
        .w_full()
        .flex_none()
        .flex()
        .items_center()
        .bg(theme.panel)
        .text_color(theme.ink)
        .hover(|style| style.bg(theme.hover(theme.panel)))
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, IntoElement, MouseMoveEvent, ParentElement as _, PlatformInput,
        Render, TestAppContext, VisualTestContext, Window, point, px, size,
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
                let fill = if y < 40. {
                    theme.hover(theme.panel)
                } else {
                    theme.panel
                };
                assert!(frame.contains(&testing::hex(fill)), "{state}: {frame}");
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_{name}"), frames);
        }
    }
}
