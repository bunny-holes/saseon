//! The examples of [`Toolbar`].

use saseon::button::{Button, ButtonVariants as _};
use saseon::icon::IconName;
use saseon::toolbar::{Toolbar, ToolbarGroup};
use saseon::{
    AnyElement, ClickEvent, Context, IntoElement, ParentElement as _, Styled as _, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["toolbar"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus"),
    ("Right", "next_in_toolbar"),
    ("Left", "previous_in_toolbar"),
];

pub(super) fn draw(_: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    let press = || {
        cx.listener(|demo, _: &ClickEvent, _, cx| {
            demo.presses += 1;
            cx.notify();
        })
    };
    div()
        .w_full()
        .max_w(px(420.))
        .child(
            Toolbar::new("editor")
                .group(
                    ToolbarGroup::new("history")
                        .label("History")
                        .child(
                            Button::icon_only("undo", IconName::Undo, "Undo")
                                .ghost()
                                .on_click(press()),
                        )
                        .child(
                            Button::icon_only("redo", IconName::Refresh, "Redo")
                                .ghost()
                                .on_click(press()),
                        ),
                )
                .group(
                    ToolbarGroup::new("clipboard")
                        .label("Clipboard")
                        .child(
                            Button::icon_only("copy", IconName::Copy, "Copy")
                                .ghost()
                                .on_click(press()),
                        )
                        .child(
                            Button::icon_only("paste", IconName::Clipboard, "Paste")
                                .ghost()
                                .on_click(press()),
                        ),
                )
                .child(
                    Button::new("find")
                        .label("Find")
                        .ghost()
                        .icon(IconName::Search)
                        .on_click(press()),
                ),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn the_arrows_go_along_it(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Toolbar, "toolbar");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Undo").ends_with("focused"));
        window.update(|window, cx| window.press("right", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Redo").ends_with("focused"));
        window.update(|window, cx| window.press("left", cx));
        window.update(|window, cx| window.press("left", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Find").ends_with("focused"));
    }
}
