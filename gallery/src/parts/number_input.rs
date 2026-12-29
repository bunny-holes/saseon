//! The examples of [`NumberInput`].

use saseon::input::{InputState, NumberInput};
use saseon::{
    AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Styled as _,
    Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["number-input"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus_field"),
    ("Up", "step_up"),
    ("Down", "step_down"),
];

/// The number, made the first time it is drawn: an input's state needs the window.
pub(super) fn prepare(_: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let state: Entity<InputState> = cx.new(|cx| {
        InputState::new(window, cx)
            .default_value("2")
            .min(1.)
            .max(12.)
            .step(1.)
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<InputState>().ok())
    else {
        return div().into_any_element();
    };
    div()
        .w(px(180.))
        .child(NumberInput::new(&state).accessibility_label("Copies"))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn up_and_down_step_it(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::NumberInput, "number-input");
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("up", cx));
        window.update(|window, cx| window.press("up", cx));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Copies").contains("numeric_value=3.0"));
    }
}
