use saseon::component::tab::{Tab, TabBar, TabVariant};
use saseon::test::{a11y_tree, open};
use saseon::{
    Context, IntoElement, Modifiers, MouseButton, ParentElement as _, Render, Styled as _,
    TestAppContext, VisualTestContext, Window, div, px, size,
};

#[derive(Default)]
struct Strips(Vec<(usize, usize)>);

impl Render for Strips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .children(["primary", "other"].map(|id| {
                let view = cx.entity();
                TabBar::new(id)
                    .accessibility_label(id)
                    .with_variant(TabVariant::Underline)
                    .selected_index(0)
                    .children(["One", "Two", "Three"])
                    .child(Tab::new().label("Four").disabled(true))
                    .on_reorder(move |from, to, _, cx| view.update(cx, |s, _| s.0.push((from, to))))
            }))
    }
}

fn drag(window: &mut VisualTestContext, from: &'static str, to: &'static str, after: bool) {
    let origin = window.debug_bounds(from).expect("source").center();
    let target = window.debug_bounds(to).expect("target");
    let mut end = target.center();
    end.x += target.size.width * if after { 0.25 } else { -0.25 };
    let button = MouseButton::Left;
    let modifiers = Modifiers::none();
    window.simulate_mouse_down(origin, button, modifiers);
    let mut start = origin;
    start.x += px(6.);
    window.simulate_mouse_move(start, button, modifiers);
    window.simulate_mouse_move(end, button, modifiers);
    window.simulate_mouse_up(end, button, modifiers);
    window.run_until_parked();
}

#[saseon::test]
fn both_drop_edges_count_indices_after_removal(cx: &mut TestAppContext) {
    let (view, mut window) = open(cx, |_, _| Strips::default());
    window.simulate_resize(size(px(320.), px(90.)));
    window.run_until_parked();
    let before = a11y_tree(&mut window);
    for (from, to, after) in [
        ("primary-tab-0", "primary-tab-2", false),
        ("primary-tab-0", "primary-tab-2", true),
        ("primary-tab-2", "primary-tab-0", false),
        ("primary-tab-2", "primary-tab-0", true),
        ("primary-tab-0", "primary-tab-1", false),
        ("primary-tab-3", "primary-tab-0", false),
        ("primary-tab-0", "other-tab-2", true),
    ] {
        drag(&mut window, from, to, after);
    }
    assert_eq!(
        view.read_with(&window, |s, _| s.0.clone()),
        [(0, 1), (0, 2), (2, 0), (2, 1)]
    );
    // Reordering is controlled by the caller. No tab's selection should change here.
    for tree in [before, a11y_tree(&mut window)] {
        assert_eq!(tree.matches("selected=true").count(), 2, "{tree}");
    }
}
