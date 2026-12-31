//! A long list must fit however its popup was opened.
use super::{ContextMenuExt as _, DropdownMenu as _, PopupMenu, PopupMenuItem};
use crate::{
    button::Button,
    test::{TestQueryExt as _, TestWindowExt as _},
};
use gpui::{
    Bounds, Context, IntoElement, Modifiers, MouseButton, ParentElement as _, Pixels, Render,
    ScrollDelta, ScrollEvent, Styled as _, TestAppContext, TouchPhase, VisualTestContext, Window,
    div, point, px, size,
};

struct Menus;

fn choices(menu: PopupMenu) -> PopupMenu {
    (0..36).fold(menu.label("Choices"), |menu, n| {
        menu.item(PopupMenuItem::new(format!("Choice {n}")).checked(n == 31))
    })
}

impl Render for Menus {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(8.))
            .child(
                Button::new("choose")
                    .label("Choose")
                    .dropdown_menu(|menu, _, _| choices(menu)),
            )
            .child(
                Button::new("short")
                    .label("Short")
                    .dropdown_menu(|menu, _, _| {
                        (0..12).fold(menu.min_w(px(500.)).max_h(px(500.)), |menu, n| {
                            menu.item(PopupMenuItem::new(format!("Action {n}")))
                        })
                    }),
            )
            .child(
                Button::new("nested")
                    .label("Nested")
                    .dropdown_menu(|menu, window, cx| {
                        menu.submenu("More", window, cx, |menu, _, _| choices(menu))
                    }),
            )
            .context_menu(|menu, _, _| choices(menu))
    }
}

fn setup(cx: &mut TestAppContext) -> VisualTestContext {
    let (_, w) = crate::test::open(cx, |_, _| Menus);
    w.simulate_resize(size(px(320.), px(250.)));
    w.run_until_parked();
    w
}

fn row(w: &mut VisualTestContext, label: &str) -> Bounds<Pixels> {
    w.update(|w, _| w.find_by_label(label).bounds())
}

fn press(w: &mut VisualTestContext, key: &str) {
    w.update(|w, cx| w.press(key, cx));
    w.run_until_parked();
}

fn inside(w: &mut VisualTestContext, label: &str) {
    let menu = w.debug_bounds("menu").expect("open menu");
    item_inside(w, label, menu);
}

fn item_inside(w: &mut VisualTestContext, label: &str, menu: Bounds<Pixels>) {
    let viewport = w.update(|w, _| w.viewport_size());
    assert!(
        menu.left() >= px(0.) && menu.right() <= viewport.width,
        "{menu:?} in {viewport:?}"
    );
    assert!(
        menu.top() >= px(0.) && menu.bottom() <= viewport.height,
        "{menu:?} in {viewport:?}"
    );
    let item = row(w, label);
    assert!(
        item.top() >= menu.top() && item.bottom() <= menu.bottom(),
        "{label} {item:?} in {menu:?}"
    );
    assert!(item.size.height >= px(27.), "row shrank to {item:?}");
}

#[gpui::test]
fn a_short_menu_with_large_text_and_explicit_limits_fits_after_resize(cx: &mut TestAppContext) {
    let mut w = setup(cx);
    w.update(|w, _| w.set_rem_size(px(24.)));
    w.update(|w, cx| w.click("short", cx));
    w.run_until_parked();
    inside(&mut w, "Action 0");
    assert_eq!(row(&mut w, "Action 0").size.height, px(42.));
    press(&mut w, "end");
    inside(&mut w, "Action 11");
    w.simulate_resize(size(px(236.), px(175.)));
    w.run_until_parked();
    inside(&mut w, "Action 11");
    press(&mut w, "home");
    inside(&mut w, "Action 0");
}

#[gpui::test]
fn a_long_submenu_scrolls_independently_and_left_returns_to_its_parent(cx: &mut TestAppContext) {
    let mut w = setup(cx);
    w.simulate_resize(size(px(440.), px(280.)));
    w.run_until_parked();
    w.update(|w, cx| w.click("nested", cx));
    w.run_until_parked();
    let parent = row(&mut w, "More");
    press(&mut w, "down");
    press(&mut w, "right");
    press(&mut w, "end");
    let child = w.debug_bounds("submenu").expect("child menu");
    item_inside(&mut w, "Choice 35", child);
    assert_eq!(row(&mut w, "More"), parent);
    press(&mut w, "left");
    press(&mut w, "escape");
    assert!(w.debug_bounds("menu").is_none());
}

#[gpui::test]
fn dropdown_opens_on_the_checked_value_and_tracks_the_keyboard(cx: &mut TestAppContext) {
    let mut w = setup(cx);
    w.update(|w, cx| w.click("choose", cx));
    w.run_until_parked();
    inside(&mut w, "Choice 31");
    for (key, label) in [
        ("down", "Choice 32"),
        ("end", "Choice 35"),
        ("home", "Choice 0"),
        ("up", "Choice 35"),
        ("down", "Choice 0"),
    ] {
        press(&mut w, key);
        inside(&mut w, label);
    }
    press(&mut w, "escape");
    assert!(w.debug_bounds("menu").is_none());
}

#[gpui::test]
fn context_menu_starts_at_the_top_and_scrolls_to_the_end(cx: &mut TestAppContext) {
    let mut w = setup(cx);
    let at = point(px(312.), px(242.));
    w.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    w.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    w.run_until_parked();
    inside(&mut w, "Choice 0");
    let position = w.debug_bounds("menu").expect("open menu").center();
    for (dy, label) in [(-2000., "Choice 35"), (2000., "Choice 0")] {
        w.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
            touch_phase: TouchPhase::Moved,
            ..ScrollEvent::default()
        });
        w.run_until_parked();
        inside(&mut w, label);
    }
}
