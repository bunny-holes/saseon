//! The examples of [`Input`].

use gpui::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Styled as _, Window,
    div, px,
};
use saseon::Disableable as _;
use saseon::icon::IconName;
use saseon::input::{Input, InputState};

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
        "suffix" => cx.new(|cx| InputState::new(window, cx).placeholder("host.local")),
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
        "masked" => masked(field).into_any_element(),
        "shown" => shown(field).into_any_element(),
        "suffix" => suffix(field).into_any_element(),
        "disabled" => disabled(field).into_any_element(),
        _ => input(field).into_any_element(),
    }
}

fn input(search: &gpui::Entity<InputState>) -> impl IntoElement {
    div().w(px(320.)).child(
        Input::new(search)
            .id("search")
            .prefix(IconName::Search)
            .cleanable(true)
            .clear_label("Clear the search"),
    )
}

fn masked(token: &gpui::Entity<InputState>) -> impl IntoElement {
    div().w(px(320.)).child(
        Input::new(token)
            .id("token")
            .mask_toggle()
            .show_label("Show the token")
            .hide_label("Hide the token")
            .cleanable(true)
            .clear_label("Clear the token"),
    )
}

fn shown(token: &gpui::Entity<InputState>) -> impl IntoElement {
    div().w(px(320.)).child(
        Input::new(token)
            .id("token")
            .mask_toggle()
            .show_label("Show the token")
            .hide_label("Hide the token"),
    )
}

fn suffix(host: &gpui::Entity<InputState>) -> impl IntoElement {
    div().w(px(320.)).child(
        Input::new(host)
            .id("host")
            .aria_label("Host")
            .suffix(IconName::Lock),
    )
}

fn disabled(kept: &gpui::Entity<InputState>) -> impl IntoElement {
    div()
        .w(px(320.))
        .child(Input::new(kept).id("kept").disabled(true))
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[gpui::test]
    fn tab_reaches_it_and_escape_empties_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Input, "input");
        let text = |window: &mut gpui::VisualTestContext| {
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

    /// Tab goes on from the text to the show key, and Space and Return on it show the token and hide it again.
    #[gpui::test]
    fn space_and_return_show_and_hide_the_token(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Input, "masked");
        let field = demo.read_with(&window, |demo, _| demo.field.clone().expect("drawn"));
        let masked = |window: &mut gpui::VisualTestContext| {
            field.read_with(window, |field, _| field.presentation().is_masked())
        };
        // Tab
        window.simulate_keystrokes("tab tab");
        let key = window.update(|window, _| window.find("token-mask"));
        assert_eq!(key.focused(), Some(true));
        assert_eq!(key.label(), Some("Show the token"));
        // Space
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(!masked(&mut window));
        let key = window.update(|window, _| window.find("token-mask"));
        assert_eq!(key.label(), Some("Hide the token"));
        assert_eq!(key.checked(), Some(true));
        // Return
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(masked(&mut window));
    }

    /// The token shown starts with its text in sight, and its key hides it.
    #[gpui::test]
    fn the_shown_token_hides_from_its_key(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Input, "shown");
        let field = demo.read_with(&window, |demo, _| demo.field.clone().expect("drawn"));
        assert_eq!(
            window.update(|window, _| window.find("token")).value(),
            Some("s3cr3t")
        );
        window.update(|window, cx| window.click("token-mask", cx));
        window.run_until_parked();
        assert!(field.read_with(&window, |field, _| field.presentation().is_masked()));
    }

    /// Tab and Shift-Tab pass a disabled input by, and what is typed then does not reach it.
    #[gpui::test]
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
