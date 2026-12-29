//! The examples of the menus: [`DropdownMenu`] and [`ContextMenuExt`].

use saseon::a11y::static_text;
use saseon::button::Button;
use saseon::icon::IconName;
use saseon::list::ListItem;
use saseon::menu::{ContextMenuExt as _, DropdownMenu as _, PopupMenu, PopupMenuItem};
use saseon::{
    AnyElement, App, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Styled as _, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["dropdown-menu", "context-menu"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 6] = [
    ("Tab", "focus"),
    ("Return Space", "open_menu"),
    ("Shift-F10", "open_context_menu"),
    ("Down Up", "next_command"),
    ("Home End", "to_the_ends"),
    ("Escape", "close_menu"),
];

/// The commands both menus have, each counted as it is chosen.
fn commands(menu: PopupMenu, demo: &Entity<Demo>, wrap: bool) -> PopupMenu {
    let count = |demo: &Entity<Demo>| {
        let demo = demo.clone();
        move |_: &saseon::ClickEvent, _: &mut saseon::Window, cx: &mut App| {
            demo.update(cx, |demo, cx| {
                demo.presses += 1;
                cx.notify();
            });
        }
    };
    let flip = demo.clone();
    menu.label("Edit")
        .item(
            PopupMenuItem::new("Copy")
                .icon(IconName::Copy)
                .on_click(count(demo)),
        )
        .item(PopupMenuItem::new("Paste").disabled(true))
        .separator()
        .item(
            PopupMenuItem::new("Wrap lines")
                .checked(wrap)
                .on_click(move |_, _, cx| {
                    flip.update(cx, |demo, cx| {
                        demo.on = !demo.on;
                        cx.notify();
                    });
                }),
        )
        .item(
            PopupMenuItem::new("Remove")
                .icon(IconName::Trash)
                .danger()
                .on_click(count(demo)),
        )
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let view = cx.entity();
    let wrap = demo.on;
    let said = format!("Chosen {} times", demo.presses);
    let said = static_text("chosen", said.clone(), div().child(said));
    match example {
        "context-menu" => div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .id("note")
                    .w_full()
                    .max_w(px(320.))
                    .child(
                        ListItem::new("report")
                            .title("Quarterly report")
                            .meta("The right button or Shift-F10 opens its menu")
                            .on_click(|_, _, _| {}),
                    )
                    .context_menu(move |menu, _, _| commands(menu, &view, wrap)),
            )
            .child(said)
            .into_any_element(),
        _ => div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            .child(
                Button::new("edit")
                    .label("Edit")
                    .icon(IconName::ChevronDown)
                    .dropdown_menu(move |menu, _, _| commands(menu, &view, wrap)),
            )
            .child(said)
            .into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn return_opens_the_menu_and_the_arrows_choose(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Menu, "dropdown-menu");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Edit").ends_with("focused"));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Edit").contains("expanded=true"));
        window.update(|window, cx| window.press("end", cx));
        window.update(|window, cx| window.press("up", cx));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(
            demo.read_with(&window, |demo, _| demo.on),
            "Wrap lines turned on"
        );
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("home", cx));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Edit").contains("expanded=false"));
    }

    #[saseon::test]
    fn shift_f10_opens_the_context_menu(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Menu, "context-menu");
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("shift-f10", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 1);
    }
}
