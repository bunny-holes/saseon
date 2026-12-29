//! The examples of [`Input`].

use saseon::Disableable as _;
use saseon::icon::IconName;
use saseon::input::{Input, InputState};
use saseon::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Styled as _, Window,
    div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 5] = ["input", "masked", "shown", "suffix", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus_field"),
    ("Escape", "clear"),
    ("Space", "show_hide"),
    ("Return", "show_hide"),
];

/// The text the example holds, made the first time it is drawn: an input's state needs the window.
pub(super) fn prepare(example: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.field.is_some() {
        return;
    }
    demo.field = Some(match example {
        "masked" => cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Token")
                .default_value("s3cr3t")
                .masked(true)
                .clean_on_escape()
        }),
        "shown" => cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Token")
                .default_value("s3cr3t")
                .clean_on_escape()
        }),
        "suffix" => cx.new(|cx| InputState::new(window, cx).placeholder("0")),
        "disabled" => cx.new(|cx| InputState::new(window, cx).default_value("Read only here")),
        _ => cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Search")
                .clean_on_escape()
        }),
    });
}

pub(super) fn draw(example: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(field) = &demo.field else {
        return div().into_any_element();
    };
    match example {
        "masked" | "shown" => masked(field).into_any_element(),
        "suffix" => suffix(field).into_any_element(),
        "disabled" => disabled(field).into_any_element(),
        _ => input(field).into_any_element(),
    }
}

fn input(search: &saseon::Entity<InputState>) -> impl IntoElement {
    div().w_full().max_w(px(320.)).child(
        Input::new(search)
            .id("search")
            .prefix(IconName::Search)
            .cleanable(true)
            .clear_label("Clear the search"),
    )
}

fn masked(token: &saseon::Entity<InputState>) -> impl IntoElement {
    div().w_full().max_w(px(320.)).child(
        Input::new(token)
            .id("token")
            .mask_toggle()
            .mask_toggle_label("Show the token")
            .cleanable(true)
            .clear_label("Clear the token"),
    )
}

fn suffix(timeout: &saseon::Entity<InputState>) -> impl IntoElement {
    div().w_full().max_w(px(320.)).child(
        Input::new(timeout)
            .id("timeout")
            .accessibility_label("Timeout in seconds")
            .suffix("seconds"),
    )
}

fn disabled(kept: &saseon::Entity<InputState>) -> impl IntoElement {
    div()
        .w_full()
        .max_w(px(320.))
        .child(Input::new(kept).id("kept").disabled(true))
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn tab_reaches_it_and_escape_empties_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Input, "input");
        let text = |window: &mut saseon::VisualTestContext| {
            let field = demo.read_with(window, |demo, _| demo.field.clone().expect("drawn"));
            field.read_with(window, |field, _| field.value().to_string())
        };
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("search")).focused(),
            Some(true)
        );
        window.simulate_input("saseon");
        assert_eq!(text(&mut window), "saseon");
        // Escape
        window.simulate_keystrokes("escape");
        assert_eq!(text(&mut window), "");
    }

    /// Tab goes on from the text to the key after it, and Space and Return on it show the token and hide it again.
    #[saseon::test]
    fn space_and_return_show_and_hide_the_token(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Input, "masked");
        let field = demo.read_with(&window, |demo, _| demo.field.clone().expect("drawn"));
        let shows = |window: &mut saseon::VisualTestContext| {
            window.run_until_parked();
            let key = window.update(|window, _| window.find("token-reveal"));
            assert_eq!(key.label(), Some("Show the token"));
            let masked = field.read_with(window, |field, _| field.presentation().is_masked());
            assert_eq!(key.checked(), Some(!masked));
            !masked
        };
        // Tab
        window.simulate_keystrokes("tab tab");
        let key = window.update(|window, _| window.find("token-reveal"));
        assert_eq!(key.focused(), Some(true));
        assert!(!shows(&mut window));
        // Space
        window.update(|window, cx| window.press("space", cx));
        assert!(shows(&mut window));
        // Return
        window.update(|window, cx| window.press("enter", cx));
        assert!(!shows(&mut window));
    }

    /// Tab and Shift-Tab pass a disabled input by, and what is typed then does not reach it.
    #[saseon::test]
    fn a_disabled_input_keeps_its_text_and_tab_passes_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Input, "disabled");
        let field = demo.read_with(&window, |demo, _| demo.field.clone().expect("drawn"));
        assert!(field.read_with(&window, |field, _| field.presentation().is_disabled()));
        // Tab
        assert!(reaches_nothing(&mut window));
        window.simulate_keystrokes("shift-tab");
        assert_eq!(
            window.update(|window, _| window.find("kept")).focused(),
            Some(false)
        );
        window.simulate_input("more");
        assert_eq!(
            field.read_with(&window, |field, _| field.value().to_string()),
            "Read only here"
        );
    }
}
