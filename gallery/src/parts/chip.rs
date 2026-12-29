//! The examples of [`Chip`].

use saseon::a11y::static_text;
use saseon::chip::Chip;
use saseon::icon::IconName;
use saseon::theme::Tone;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, div};
use saseon::{Disableable as _, Sizable as _};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 5] = ["chip", "counted", "toned", "small", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] =
    [("Tab", "focus"), ("Space", "press"), ("Return", "press")];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "counted" => counted().into_any_element(),
        "toned" => toned().into_any_element(),
        "small" => small().into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => chip(demo, cx).into_any_element(),
    }
}

fn chip(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let said = match demo.presses {
        0 => "Not pressed yet".to_owned(),
        presses => format!("Pressed {presses} times"),
    };
    row()
        .child(Chip::new("plain", "Off"))
        .child(
            Chip::new("open", "Open").on_click(cx.listener(|demo, _, _, cx| {
                demo.presses += 1;
                cx.notify();
            })),
        )
        .child(static_text("said", said.clone(), div().child(said)))
}

fn counted() -> impl IntoElement {
    row()
        .child(Chip::new("live", "Live").dot(Tone::Success).count(12))
        .child(
            Chip::icon_only("folders", IconName::Folder, "Folders")
                .accessibility_label("In three folders")
                .count(3),
        )
}

fn toned() -> impl IntoElement {
    row()
        .child(
            Chip::new("retry", "Retry")
                .icon(IconName::Refresh)
                .tone(Tone::Error),
        )
        .child(Chip::new("waiting", "Waiting").tone(Tone::Warning))
        .child(Chip::new("done", "Done").tone(Tone::Success))
}

fn small() -> impl IntoElement {
    row()
        .child(Chip::new("small", "Small").small())
        .child(Chip::new("xsmall", "Extra small").xsmall())
}

fn disabled() -> impl IntoElement {
    Chip::new("disabled", "Open")
        .on_click(|_, _, _| {})
        .disabled(true)
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_reaches_a_tag_that_acts_and_space_and_return_press_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Chip, "chip");
        // Tab: past the tag that does nothing, to the one that acts
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("open")).focused(),
            Some(true)
        );
        // Space, Return
        window.update(|window, cx| window.press("space", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 2);
    }

    #[saseon::test]
    fn a_disabled_tag_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Chip, "disabled");
        window.simulate_keystrokes("tab");
        let tag = window.update(|window, _| window.find("disabled"));
        assert_ne!(tag.focused(), Some(true));
        assert_eq!(tag.disabled(), Some(true));
    }
}
