//! The examples of [`Button`].

use gpui::{AnyElement, ClickEvent, Context, IntoElement, ParentElement as _, div};
use saseon::a11y::static_text;
use saseon::button::{Button, ButtonVariants as _};
use saseon::draw::Cut;
use saseon::icon::IconName;
use saseon::{Disableable as _, Selectable as _, Sizable as _};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 8] = [
    "button", "variants", "danger", "sizes", "icon", "cut", "chosen", "disabled",
];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] =
    [("Tab", "focus"), ("Space", "press"), ("Return", "press")];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "variants" => variants().into_any_element(),
        "danger" => danger().into_any_element(),
        "sizes" => sizes().into_any_element(),
        "icon" => icon().into_any_element(),
        "cut" => cut().into_any_element(),
        "chosen" => chosen(demo, cx).into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => button(demo, cx).into_any_element(),
    }
}

fn button(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let said = match demo.presses {
        0 => "Not pressed yet".to_owned(),
        1 => "Pressed once".to_owned(),
        presses => format!("Pressed {presses} times"),
    };
    row()
        .child(Button::new("save").label("Save").on_click(cx.listener(
            |demo, _: &ClickEvent, _, cx| {
                demo.presses += 1;
                cx.notify();
            },
        )))
        .child(static_text("said", said.clone(), div().child(said)))
}

fn variants() -> impl IntoElement {
    row()
        .child(
            Button::new("default")
                .label("Default")
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("primary")
                .label("Primary")
                .primary()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("plate")
                .label("Plate")
                .plate()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("ghost")
                .label("Ghost")
                .ghost()
                .on_click(|_, _, _| {}),
        )
}

fn danger() -> impl IntoElement {
    row()
        .child(
            Button::new("end")
                .label("End")
                .danger()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("remove")
                .label("Remove")
                .icon(IconName::Trash)
                .danger()
                .outline()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::icon_only("stop", IconName::Close, "Stop")
                .danger_ghost()
                .on_click(|_, _, _| {}),
        )
}

fn sizes() -> impl IntoElement {
    row()
        .child(Button::new("medium").label("Medium").on_click(|_, _, _| {}))
        .child(
            Button::new("small")
                .label("Small")
                .small()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("xsmall")
                .label("Extra small")
                .xsmall()
                .on_click(|_, _, _| {}),
        )
}

fn icon() -> impl IntoElement {
    row()
        .child(
            Button::new("copy")
                .label("Copy")
                .icon(IconName::Copy)
                .on_click(|_, _, _| {}),
        )
        .child(Button::icon_only("settings", IconName::Settings, "Settings").on_click(|_, _, _| {}))
}

fn cut() -> impl IntoElement {
    row()
        .child(
            Button::new("go")
                .label("Go ahead")
                .plate()
                .cut(Cut::bottom_right(9.))
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("later")
                .label("Later")
                .cut(Cut::top_right_and_bottom_left(9.))
                .on_click(|_, _, _| {}),
        )
}

fn chosen(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    Button::new("library")
        .label("Library")
        .selected(demo.on)
        .on_click(cx.listener(|demo, _: &ClickEvent, _, cx| {
            demo.on = !demo.on;
            cx.notify();
        }))
}

fn disabled() -> impl IntoElement {
    row()
        .child(Button::new("locked").label("Save").disabled(true))
        .child(
            Button::new("locked-primary")
                .label("Save")
                .primary()
                .disabled(true),
        )
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    #[gpui::test]
    fn tab_reaches_it_and_space_and_return_press_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Button, "button");
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("save")).focused(),
            Some(true)
        );
        // Space, then Return
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 2);
    }

    #[gpui::test]
    fn a_disabled_button_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Button, "disabled");
        window.simulate_keystrokes("tab");
        assert_ne!(
            window.update(|window, _| window.find("locked")).focused(),
            Some(true)
        );
        assert_eq!(
            window.update(|window, _| window.find("locked")).disabled(),
            Some(true)
        );
    }
}
