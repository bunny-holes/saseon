//! The examples of [`LiveRegion`].

use saseon::ActiveTheme as _;
use saseon::button::Button;
use saseon::live_region::LiveRegion;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["live-region"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Space", "say_it")];

pub(super) fn draw(_: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    live_region(demo, cx).into_any_element()
}

fn live_region(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let said = match demo.presses {
        0 => "Nothing saved yet".to_owned(),
        1 => "Saved once".to_owned(),
        presses => format!("Saved {presses} times"),
    };
    row()
        .child(
            Button::new("save")
                .label("Save")
                .on_click(cx.listener(|demo, _, _, cx| {
                    demo.presses += 1;
                    cx.notify();
                })),
        )
        .child(LiveRegion::new("status", said).text_color(cx.theme().muted()))
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::{self, TestWindowExt as _};

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn space_on_the_button_changes_what_the_region_says(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::LiveRegion, "live-region");
        assert!(test::a11y_tree(&mut window).contains("Nothing saved yet"));
        // Tab, Space
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        let tree = test::a11y_tree(&mut window);
        assert!(tree.contains("Saved once"), "{tree}");
    }
}
