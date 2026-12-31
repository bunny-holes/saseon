//! Exercise the real field with both the small list and the virtual list.
use super::{Select, SelectState};
use crate::test::{TestQueryExt as _, TestWindowExt as _};
use gpui::{
    AppContext as _, Context, Entity, IntoElement, Modifiers, ParentElement as _, Render, Role,
    ScrollDelta, ScrollEvent, Styled as _, TestAppContext, TouchPhase, VisualTestContext, Window,
    div, point, px, size,
};
use gpui_base::IndexPath;

struct Form(Entity<SelectState<Vec<String>>>);

impl Render for Form {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p(px(8.)).w_full().child(
            Select::new(&self.0)
                .id("scheme")
                .accessibility_label("Scheme")
                .menu_width(px(440.)),
        )
    }
}

fn open(cx: &mut TestAppContext, count: usize) -> (Entity<Form>, VisualTestContext) {
    open_at(cx, count, count - 2)
}

fn open_at(
    cx: &mut TestAppContext,
    count: usize,
    selected: usize,
) -> (Entity<Form>, VisualTestContext) {
    let (form, mut w) = crate::test::open(cx, |w, cx| {
        let items = (0..count).map(|i| format!("Color {i}")).collect();
        Form(cx.new(|cx| SelectState::new(items, Some(IndexPath::new(selected)), w, cx)))
    });
    w.update(|w, _| w.set_rem_size(px(22.)));
    w.simulate_resize(size(px(280.), px(230.)));
    w.run_until_parked();
    w.update(|w, cx| w.click("scheme", cx));
    w.run_until_parked();
    let active = form.read_with(&w, |form, cx| form.0.read(cx).picker.highlighted);
    assert_eq!(active, Some(selected), "start on the committed value");
    (form, w)
}

#[gpui::test]
fn the_cut_corner_cannot_highlight_or_choose_an_option(cx: &mut TestAppContext) {
    let (form, mut w) = open_at(cx, 40, 1);
    w.update(|w, cx| {
        w.set_rem_size(px(16.));
        w.render_frame(cx);
    });
    w.run_until_parked();
    let list = w.debug_bounds("listbox").expect("open list");
    let first = w.update(|w, _| w.find_by_label("Color 0").bounds());
    assert!(
        (list.right() - first.right()).abs() <= px(5.),
        "{list:?} {first:?}"
    );
    let corner = first.top_right() + point(px(-1.), px(1.));
    w.simulate_mouse_move(corner, None, Modifiers::none());
    w.run_until_parked();
    let highlighted = form.read_with(&w, |form, cx| form.0.read(cx).picker.highlighted);
    assert_eq!(highlighted, Some(1), "{list:?} {first:?} {corner:?}");
    w.simulate_click(corner, Modifiers::none());
    w.run_until_parked();
    w.update(|w, _| assert_eq!(w.find("scheme").value(), Some("Color 1")));
    w.simulate_click(first.center(), Modifiers::none());
    w.run_until_parked();
    w.update(|w, _| assert_eq!(w.find("scheme").value(), Some("Color 0")));
}

#[gpui::test]
fn a_wheel_can_reach_an_unseen_end_on_the_first_scroll(cx: &mut TestAppContext) {
    let (_, mut w) = open_at(cx, 37, 12);
    visible(&mut w, "Color 12");
    for (dy, label) in [(-4000., "Color 36"), (4000., "Color 0")] {
        let position = w.debug_bounds("listbox").expect("open list").center();
        w.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        });
        w.run_until_parked();
        visible(&mut w, label);
    }
}

fn visible(w: &mut VisualTestContext, label: &str) {
    let bounds = w.debug_bounds("listbox").expect("open list");
    w.update(|w, _| {
        let size = w.viewport_size();
        assert!(
            bounds.left() >= px(0.) && bounds.right() <= size.width,
            "{bounds:?} in {size:?}"
        );
        assert!(
            bounds.top() >= px(0.) && bounds.bottom() <= size.height,
            "{bounds:?} in {size:?}"
        );
        let option = w.find_by_label(label);
        assert_eq!(option.role(), Some(Role::ListBoxOption));
        let row = option.bounds();
        assert!(
            row.top() >= bounds.top() && row.bottom() <= bounds.bottom(),
            "{label} {row:?} in {bounds:?}"
        );
    });
}

fn press(w: &mut VisualTestContext, key: &str) {
    w.update(|w, cx| w.press(key, cx));
    w.run_until_parked();
}

#[gpui::test]
fn virtual_options_stay_in_the_window_and_only_confirm_commits(cx: &mut TestAppContext) {
    let (_, mut w) = open(cx, 40);
    visible(&mut w, "Color 38");
    w.update(|w, _| {
        assert_eq!(w.find("scheme").role(), Some(Role::ComboBox));
        assert_eq!(w.find_by_label("Color 38").selected(), Some(true));
        assert!(w.find_all_by_role(Role::ListBoxOption).len() < 40);
    });
    press(&mut w, "home");
    visible(&mut w, "Color 0");
    press(&mut w, "end");
    visible(&mut w, "Color 39");
    press(&mut w, "escape");
    assert!(w.debug_bounds("listbox").is_none());
    w.update(|w, _| assert_eq!(w.find("scheme").value(), Some("Color 38")));
    press(&mut w, "space");
    press(&mut w, "home");
    let position = w.debug_bounds("listbox").expect("reopened list").center();
    w.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-4000.))),
        touch_phase: TouchPhase::Moved,
        ..Default::default()
    });
    w.run_until_parked();
    visible(&mut w, "Color 39");
    let last = w.update(|w, _| w.find_by_label("Color 39").bounds().center());
    w.simulate_click(last, Modifiers::none());
    w.run_until_parked();
    w.update(|w, _| assert_eq!(w.find("scheme").value(), Some("Color 39")));
}

#[gpui::test]
fn a_short_list_also_reveals_the_selected_item_and_follows_the_keys(cx: &mut TestAppContext) {
    let (_, mut w) = open(cx, 10);
    visible(&mut w, "Color 8");
    press(&mut w, "down");
    visible(&mut w, "Color 9");
    press(&mut w, "down");
    visible(&mut w, "Color 0");
    press(&mut w, "enter");
    w.update(|w, _| assert_eq!(w.find("scheme").value(), Some("Color 0")));
}

#[gpui::test]
fn changing_the_committed_value_reveals_it_in_an_open_list(cx: &mut TestAppContext) {
    let (form, mut w) = open(cx, 40);
    w.update(|w, cx| {
        let field = form.read(cx).0.clone();
        field.update(cx, |field, cx| {
            field.set_selected_index(Some(IndexPath::new(2)), w, cx);
        });
    });
    w.run_until_parked();
    visible(&mut w, "Color 2");
    w.update(|w, _| assert_eq!(w.find_by_label("Color 2").selected(), Some(true)));
    press(&mut w, "down");
    press(&mut w, "enter");
    w.update(|w, _| assert_eq!(w.find("scheme").value(), Some("Color 3")));
}
