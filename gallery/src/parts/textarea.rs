//! The examples of [`Textarea`].

use saseon::input::{Textarea, TextareaState};
use saseon::{
    AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Styled as _,
    Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["textarea"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus_field"), ("Return", "new_line")];

/// The text, made the first time it is drawn: a text area's state needs the window.
pub(super) fn prepare(_: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let state: Entity<TextareaState> = cx.new(|cx| {
        TextareaState::new(window, cx)
            .auto_grow(3, 8)
            .placeholder("What changed, and why")
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<TextareaState>().ok())
    else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .max_w(px(360.))
        .child(Textarea::new(&state).id("message"))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn return_starts_a_new_line(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Textarea, "textarea");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "What changed, and why").contains("focused"));
        window.simulate_input("One");
        window.update(|window, cx| window.press("enter", cx));
        window.simulate_input("Two");
        window.run_until_parked();
        assert!(line(&mut window, "What changed, and why").contains("value=\"One\\nTwo\""));
    }
}
