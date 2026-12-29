//! The examples of [`OtpInput`].

use saseon::input::{OtpInput, OtpState};
use saseon::{AnyElement, AppContext as _, Context, Entity, IntoElement, Window, div};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["otp-input", "masked"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus_field"), ("Backspace", "take_the_last")];

/// The code, made the first time it is drawn: its state needs the window.
pub(super) fn prepare(example: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let masked = example == "masked";
    let state: Entity<OtpState> = cx.new(|cx| {
        OtpState::new(6, window, cx)
            .default_value("2468")
            .masked(masked)
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<OtpState>().ok())
    else {
        return div().into_any_element();
    };
    OtpInput::new(&state).groups(2).into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn digits_fill_it_and_backspace_takes_the_last(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::OtpInput, "otp-input");
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("backspace", cx));
        window.update(|window, cx| window.press("1", cx));
        window.update(|window, cx| window.press("3", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Code").contains("value=24613"));
    }
}
