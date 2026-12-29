//! The examples of the code editor.

use saseon::input::{Editor, EditorState};
use saseon::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Styled as _, Window,
    div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["code"];

/// The keys the page lists: those of the field.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus_field"), ("Return", "new_line")];

/// The editor's state, with a few lines in it, made the first time it is drawn.
pub(super) fn prepare(_: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let code = cx.new(|cx| {
        EditorState::new(window, cx)
            .line_number(true)
            .default_value("fn greet(name: &str) -> String {\n    format!(\"Hello, {name}!\")\n}\n")
    });
    demo.held = Some(code.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(code) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<EditorState>().ok())
    else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .max_w(px(420.))
        .child(Editor::new(&code).h(px(160.)))
        .into_any_element()
}
