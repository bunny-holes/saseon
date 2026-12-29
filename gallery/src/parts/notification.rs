//! The examples of [`Notification`].

use saseon::WindowExt as _;
use saseon::button::Button;
use saseon::icon::IconName;
use saseon::notification::Notification;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["notification", "shown", "titled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Space", "push_note")];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "shown" => shown().into_any_element(),
        "titled" => titled().into_any_element(),
        _ => notification().into_any_element(),
    }
}

fn notification() -> impl IntoElement {
    Button::new("push")
        .label("Copy")
        .icon(IconName::Copy)
        .on_click(|_, window, cx| {
            window.push_notification(
                Notification::new()
                    .icon(IconName::Copy)
                    .accessibility_label("Copied twelve lines")
                    .part("Copied")
                    .part("12 lines"),
                cx,
            );
        })
}

fn shown() -> impl IntoElement {
    Notification::new()
        .icon(IconName::Copy)
        .accessibility_label("Copied twelve lines")
        .part("Copied")
        .part("12 lines")
}

/// GPUI Kit's notification: its type's icon, a title over a message.
fn titled() -> impl IntoElement {
    div()
        .w_full()
        .max_w(px(360.))
        .child(Notification::error("Check your connection and try again.").title("Request failed"))
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_reaches_the_button_and_space_shows_the_note(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Notification, "notification");
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("push")).focused(),
            Some(true)
        );
        assert!(window.debug_bounds("toast").is_none());
        // Space
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(window.debug_bounds("toast").is_some());
    }
}
