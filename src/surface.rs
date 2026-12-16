//! Re-exported from `saseon-core`: see [`saseon_core::surface`].

pub use saseon_core::surface::*;

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Bounds, ClickEvent, Context, IntoElement, Modifiers, MouseButton,
        ParentElement as _, Pixels, Point, Render, Styled as _, TestAppContext, Window, div, point,
        px, size,
    };

    use super::*;
    use crate::Sizable as _;
    use crate::assets::Assets;
    use crate::button::Button;
    use crate::styled::ThemeStyled as _;
    use crate::test::{self, SceneTest};
    use crate::theme::{ActiveTheme as _, Fill, Scheme, Theme, ThemeMode};

    #[derive(Default)]
    struct Probe {
        heard: Vec<String>,
        size: Option<(f32, f32)>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .p(px(10.))
                .child(Button::new("before").label("Before").on_click(|_, _, _| {}))
                .child(
                    Surface::new("picture", "Picture")
                        .relative()
                        .w(px(200.))
                        .h(px(120.))
                        .fill(Fill::Panel2, &theme)
                        .on_press(cx.listener(|this, at: &Point<Pixels>, _, _| {
                            this.heard.push(format!("press {at:?}"));
                        }))
                        .on_drag(cx.listener(|this, at: &Point<Pixels>, _, _| {
                            this.heard.push(format!("drag {at:?}"));
                        }))
                        .on_release(cx.listener(|this, (): &(), _, _| {
                            this.heard.push("release".to_owned());
                        }))
                        .on_click(cx.listener(|this, event: &ClickEvent, _, _| {
                            this.heard.push(format!("click {}", event.click_count()));
                        }))
                        .on_measure(cx.listener(|this, bounds: &Bounds<Pixels>, _, _| {
                            this.size =
                                Some((f32::from(bounds.size.width), f32::from(bounds.size.height)));
                        }))
                        .child(
                            div().absolute().top(px(8.)).right(px(8.)).child(
                                Button::new("on-top")
                                    .label("On top")
                                    .small()
                                    .on_click(|_, _, _| {}),
                            ),
                        ),
                )
                .child(Button::new("after").label("After").on_click(|_, _, _| {}))
        }
    }

    #[gpui::test]
    fn the_area_reports_the_pointer_and_its_size(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        let (probe, mut window) = test::open(cx, |_, _| Probe::default());
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["picture", "on-top"])
            )
        );
        assert_eq!(probe.read_with(&window, |p, _| p.size), Some((200., 120.)));
        // A press, a pull and a let go, then a click.
        let at = window.debug_bounds("picture").expect("drawn").center();
        window.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(
            at + point(px(12.), px(0.)),
            MouseButton::Left,
            Modifiers::none(),
        );
        window.simulate_mouse_up(
            at + point(px(12.), px(0.)),
            MouseButton::Left,
            Modifiers::none(),
        );
        window.simulate_click(at, Modifiers::none());
        insta::assert_snapshot!("heard", probe.read_with(&window, |p, _| p.heard.join("\n")));
        // The area is not a control: Tab goes from the button before it to the control on it, then past it.
        window.simulate_keystrokes("tab tab");
        window.run_until_parked();
        assert!(test::a11y_tree(&mut window).contains("Button \"On top\""));
        window.simulate_keystrokes("tab");
        window.run_until_parked();
        insta::assert_snapshot!("keyboard", test::a11y_tree(&mut window));
    }

    #[test]
    fn the_area_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(240.), px(240.)), |_, cx| {
                cx.new(|_| Probe::default())
            });
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
