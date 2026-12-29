//! The examples of [`DropdownButton`].

use saseon::a11y::static_text;
use saseon::button::{Button, ButtonVariants as _, DropdownButton};
use saseon::menu::PopupMenuItem;
use saseon::{AnyElement, App, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["dropdown-button"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus"),
    ("Return Space", "press"),
    ("Down Up", "next_command"),
];

pub(super) fn draw(_: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let count = |cx: &Context<Demo>| {
        let view = cx.entity();
        move |_: &saseon::ClickEvent, _: &mut saseon::Window, cx: &mut App| {
            view.update(cx, |demo, cx| {
                demo.presses += 1;
                cx.notify();
            });
        }
    };
    let (save_as, save_all) = (count(cx), count(cx));
    let said = format!("Saved {} times", demo.presses);
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .child(
            DropdownButton::new("save")
                .plate()
                .button(Button::new("save-button").label("Save").on_click(count(cx)))
                .menu_accessibility_label("More ways to save")
                .dropdown_menu(move |menu, _, _| {
                    let (save_as, save_all) = (save_as.clone(), save_all.clone());
                    menu.item(PopupMenuItem::new("Save as").on_click(save_as))
                        .item(PopupMenuItem::new("Save all").on_click(save_all))
                }),
        )
        .child(static_text("saved", said.clone(), div().child(said)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn the_button_saves_and_the_menu_saves_otherwise(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::DropdownButton, "dropdown-button");
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 1);
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("up", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 2);
    }
}
