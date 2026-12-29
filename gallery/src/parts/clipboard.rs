//! The examples of [`Clipboard`].

use saseon::clipboard::Clipboard;
use saseon::{ActiveTheme as _, Sizable as _, styled::ThemeStyled as _, text::Step};
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["clipboard", "label"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Return Space", "copy")];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "label" => Clipboard::new("copy-link")
            .label("Copy link")
            .small()
            .value("https://saseon.xiyo.dev")
            .into_any_element(),
        _ => div()
            .flex()
            .items_center()
            .gap(px(8.))
            .step(Step::Mono)
            .text_color(cx.theme().ink())
            .child("cargo add saseon")
            .child(Clipboard::new("copy").value("cargo add saseon"))
            .into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn return_copies_the_command(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Clipboard, "clipboard");
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("cargo add saseon")
        );
        cx.write_to_clipboard(saseon::ClipboardItem::new_string(String::new()));
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(2));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("cargo add saseon")
        );
    }
}
