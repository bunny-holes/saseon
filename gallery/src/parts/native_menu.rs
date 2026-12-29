//! The examples of [`NativeMenu`].

use saseon::ActiveTheme as _;
use saseon::IconName;
use saseon::native_menu::NativeMenu;
use saseon::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement as _, Styled as _, actions, div, point, px,
};

use super::Demo;

actions!(gallery_native_menu, [Cut, Copy, Paste, WordWrap, Recent]);

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["native-menu"];

/// The keys the page lists: none, as the place takes no focus; the right button opens the menu.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

/// The menu: commands, one with an icon, one greyed, a check and a submenu.
fn menu() -> NativeMenu {
    NativeMenu::new()
        .menu("Cut", Box::new(Cut))
        .menu_with_icon("Copy", IconName::Copy, Box::new(Copy))
        .menu_with_disabled("Paste", true, Box::new(Paste))
        .separator()
        .menu_with_check("Word Wrap", true, Box::new(WordWrap))
        .submenu(
            "Open Recent",
            NativeMenu::new()
                .menu("project-a", Box::new(Recent))
                .menu("project-b", Box::new(Recent)),
        )
}

pub(super) fn draw(_: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    let theme = *cx.theme();
    div()
        .id("native-menu")
        .w_full()
        .max_w(px(360.))
        .h(px(120.))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_dashed()
        .border_color(theme.hair())
        .text_color(theme.muted())
        .child("Right-click here")
        .on_mouse_down(MouseButton::Right, |event: &MouseDownEvent, window, cx| {
            let at = point(event.position.x + px(4.), event.position.y);
            menu().show(at, window, cx);
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::{MouseButton, TestAppContext, point, px};

    use super::super::Part;
    use super::super::tests::{line, open, reaches_nothing};

    #[saseon::test]
    fn the_right_button_opens_it(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::NativeMenu, "native-menu");
        assert!(reaches_nothing(&mut window));
        window.simulate_mouse_down(
            point(px(120.), px(60.)),
            MouseButton::Right,
            saseon::Modifiers::none(),
        );
        window.run_until_parked();
        assert!(line(&mut window, "Word Wrap").contains("toggled=True"));
    }
}
