//! The examples of [`Surface`].

use saseon::ActiveTheme as _;
use saseon::a11y::static_text;
use saseon::styled::ThemeStyled as _;
use saseon::surface::Surface;
use saseon::text::Step;
use saseon::theme::{Fill, Tone};
use saseon::{
    AnyElement, Context, IntoElement, ParentElement as _, Pixels, Point, Styled as _, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["surface"];

/// The keys the page lists: none, as an area is not a control; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(_: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    surface(demo, cx).into_any_element()
}

fn surface(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let theme = *cx.theme();
    let said = demo.pressed.map_or_else(
        || "Press the picture".to_owned(),
        |(x, y)| format!("Pressed at {x:.0}, {y:.0}"),
    );
    Surface::new("picture", "Picture")
        .w_full()
        .max_w(px(420.))
        .h(px(120.))
        .flex()
        .items_center()
        .justify_center()
        .fill(Fill::Panel2, &theme)
        .on_press(cx.listener(|demo, at: &Point<Pixels>, _, cx| {
            demo.pressed = Some((f32::from(at.x), f32::from(at.y)));
            cx.notify();
        }))
        .child(static_text(
            "said",
            said.clone(),
            div()
                .step(Step::Small)
                .tone(Tone::Muted, &theme)
                .child(said),
        ))
}

#[cfg(test)]
mod tests {
    use saseon::{Modifiers, TestAppContext};

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn it_hears_the_pointer_and_takes_no_focus(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Surface, "surface");
        assert_eq!(demo.read_with(&window, |demo, _| demo.pressed), None);
        let at = window.debug_bounds("picture").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert!(demo.read_with(&window, |demo, _| demo.pressed).is_some());
        assert!(reaches_nothing(&mut window));
    }
}
