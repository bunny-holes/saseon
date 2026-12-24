//! Re-exported from `saseon-core`: see [`saseon_core::a11y`].

use gpui::{Div, IntoElement, Stateful};
use gpui_base::A11yDisabledExt as _;

pub use saseon_core::a11y::*;

/// `control`, a box that has the focus itself, telling the scroll areas around it where it is: they bring it into view
/// when Tab reaches it, as they do the behaviour layer's own controls. Call it last, since it takes no children any more.
pub(crate) fn brought_into_view(control: Stateful<Div>) -> impl IntoElement {
    // The behaviour layer has no other way in than its mark of a disabled control, which nothing is marked with here.
    control.a11y_disabled(false)
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Div, Element, InteractiveElement, IntoElement, ParentElement,
        Render, Role, Stateful, StatefulInteractiveElement, Styled as _, TestAppContext,
        VisualTestContext, Window, div, px, size,
    };
    use serde_json::Value;

    use super::*;
    use crate::assets::Assets;
    use crate::label::Label;
    use crate::test::{self, SceneTest};

    fn probe() -> impl Element {
        div().id("probe").role(Role::Button).aria_label("Probe")
    }

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().child(disabled(probe()))
        }
    }

    /// A notice and a micro line at (100, 100), each read as static text, or drawn only when `said` is false.
    struct Lines {
        said: bool,
    }

    impl Render for Lines {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let notice = div()
                .debug_selector(|| "notice".to_owned())
                .child("Nothing here yet.");
            let name = Label::micro("PORT").debug_selector(|| "name".to_owned());
            let (notice, name) = if self.said {
                (
                    static_text("notice", "Nothing here yet.", notice).into_any_element(),
                    static_text("name", "Port", name).into_any_element(),
                )
            } else {
                (notice.into_any_element(), name.into_any_element())
            };
            div()
                .absolute()
                .left(px(100.))
                .top(px(100.))
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .child(notice)
                .child(name)
        }
    }

    fn structure_of(cx: &mut TestAppContext, said: bool) -> String {
        let (_lines, window) = cx.add_window_view(|_, _| Lines { said });
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        format!(
            "{}\n{}",
            test::a11y_tree(&mut window),
            test::boxes(&mut window, &["notice", "name"])
        )
    }

    #[gpui::test]
    fn static_text_is_read_where_it_stands(cx: &mut TestAppContext) {
        insta::assert_snapshot!("structure_static_text", structure_of(cx, true));
    }

    #[gpui::test]
    fn static_text_keeps_the_boxes_of_what_it_wraps(cx: &mut TestAppContext) {
        let boxes_of = |structure: String| {
            structure
                .split_once("\n\n")
                .map(|(_, boxes)| boxes.to_owned())
                .expect("the boxes follow the tree")
        };
        assert_eq!(
            boxes_of(structure_of(cx, true)),
            boxes_of(structure_of(cx, false))
        );
    }

    #[test]
    fn static_text_draws_what_it_wraps_as_it_was() {
        let scene_of = |said: bool| {
            SceneTest::new(Assets).draw(size(px(300.), px(160.)), move |_, cx| {
                cx.new(|_| Lines { said })
            })
        };
        let said = scene_of(true);
        assert_eq!(
            said.lines().filter(|line| line.starts_with("text")).count(),
            2,
            "both lines are drawn: {said}"
        );
        assert_eq!(said, scene_of(false));
    }

    /// GPUI's test platform drops the tree it is sent and its JSON dump leaves out the disabled flag, so the flag is
    /// read from the node the element writes, and the tree shows that the wrapper kept the element in it.
    #[gpui::test]
    fn a_disabled_element_is_reported_disabled(cx: &mut TestAppContext) {
        let mut node = accesskit::Node::new(Role::Button);
        disabled(probe()).write_a11y_info(&mut node);
        assert!(node.is_disabled());
        assert_eq!(node.label(), Some("Probe"));
        let mut enabled = accesskit::Node::new(Role::Button);
        probe().write_a11y_info(&mut enabled);
        assert!(!enabled.is_disabled(), "the flag comes from the wrapper");

        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        window.simulate_accessibility_activation();
        window.run_until_parked();
        let tree: Value = serde_json::from_str(
            &window
                .update(|window, _| window.debug_a11y_tree_json())
                .expect("the tree is dumped"),
        )
        .expect("the dump is JSON");
        let aria = &tree["nodes"]
            .as_object()
            .expect("the dump has nodes")
            .values()
            .find(|node| node["element_id"] == "Name(\"probe\")")
            .expect("the wrapped element stays in the tree")["aria"];
        assert_eq!(aria["role"], "Button");
        assert_eq!(aria["label"], "Probe");
    }

    fn dialog() -> Stateful<Div> {
        div().id("dialog").role(Role::Dialog).aria_label("Sure?")
    }

    fn content() -> Stateful<Div> {
        div().id("content").role(Role::Group).aria_label("Content")
    }

    /// The node GPUI would make for `element`: one of its role, with what the element writes on it.
    fn node_of(element: &impl Element) -> accesskit::Node {
        let mut node = accesskit::Node::new(element.a11y_role().expect("the element has a role"));
        element.write_a11y_info(&mut node);
        node
    }

    /// GPUI's test platform drops the tree it is sent and its JSON dump leaves out the modal and hidden flags, so they
    /// are read from the node each element writes.
    #[test]
    fn a_modal_dialog_is_reported_modal_and_keeps_the_rest_of_its_node() {
        let marked = modal(dialog());
        assert_eq!(Element::id(&marked), Element::id(&dialog()));
        assert_eq!(marked.a11y_role(), Some(Role::Dialog));
        let node = node_of(&marked);
        assert!(node.is_modal());
        assert!(!node.is_hidden());
        let mut expected = node_of(&dialog());
        assert!(!expected.is_modal(), "the flag comes from the wrapper");
        expected.set_modal();
        assert_eq!(node, expected, "nothing but the flag is added");
    }

    #[test]
    fn hidden_when_true_hides_the_node_and_keeps_the_rest_of_it() {
        let marked = hidden_when(true, content());
        assert_eq!(Element::id(&marked), Element::id(&content()));
        assert_eq!(marked.a11y_role(), Some(Role::Group));
        let node = node_of(&marked);
        assert!(node.is_hidden());
        assert!(!node.is_modal());
        let mut expected = node_of(&content());
        assert!(!expected.is_hidden(), "the flag comes from the wrapper");
        expected.set_hidden();
        assert_eq!(node, expected, "nothing but the flag is added");
    }

    #[test]
    fn hidden_when_false_writes_the_node_as_the_element_does() {
        let marked = hidden_when(false, content());
        assert_eq!(Element::id(&marked), Element::id(&content()));
        assert_eq!(marked.a11y_role(), Some(Role::Group));
        assert_eq!(node_of(&marked), node_of(&content()));
        assert!(!node_of(&marked).is_hidden());
    }

    #[test]
    fn the_wrappers_nest_and_keep_each_others_flags() {
        // A false outer wrapper does not clear what an inner one wrote, and the order of the wrappers does not matter.
        assert!(node_of(&hidden_when(false, hidden_when(true, content()))).is_hidden());
        assert!(node_of(&hidden_when(true, hidden_when(false, content()))).is_hidden());
        assert!(!node_of(&hidden_when(false, hidden_when(false, content()))).is_hidden());

        // A dialog opened over another dialog hides the first one, which stays modal.
        for node in [
            node_of(&hidden_when(true, modal(dialog()))),
            node_of(&modal(hidden_when(true, dialog()))),
        ] {
            assert!(node.is_modal() && node.is_hidden());
            assert_eq!(node.label(), Some("Sure?"));
        }
        let open = node_of(&hidden_when(false, modal(dialog())));
        assert!(open.is_modal() && !open.is_hidden());

        // A disabled control in hidden content keeps its flag.
        for node in [
            node_of(&hidden_when(true, disabled(probe()))),
            node_of(&disabled(hidden_when(true, probe()))),
        ] {
            assert!(node.is_disabled() && node.is_hidden());
            assert_eq!(node.label(), Some("Probe"));
        }
    }

    /// A window's content with a button in it, at (40, 40), and a dialog with a button over it, at (100, 80), when
    /// `open`. When `marked`, the dialog is modal and the content is hidden while it is open; otherwise both are
    /// plain divs.
    struct Overlay {
        open: bool,
        marked: bool,
    }

    impl Render for Overlay {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let content = content()
                .debug_selector(|| "content".to_owned())
                .absolute()
                .left(px(40.))
                .top(px(40.))
                .w(px(240.))
                .h(px(160.))
                .child(
                    div()
                        .id("act")
                        .role(Role::Button)
                        .aria_label("Act")
                        .debug_selector(|| "act".to_owned())
                        .child("Act"),
                );
            let content = if self.marked {
                hidden_when(self.open, content).into_any_element()
            } else {
                content.into_any_element()
            };
            let dialog = self.open.then(|| {
                let dialog = dialog()
                    .debug_selector(|| "dialog".to_owned())
                    .absolute()
                    .left(px(100.))
                    .top(px(80.))
                    .w(px(160.))
                    .child(
                        div()
                            .id("yes")
                            .role(Role::Button)
                            .aria_label("Yes")
                            .debug_selector(|| "yes".to_owned())
                            .child("Yes"),
                    );
                if self.marked {
                    modal(dialog).into_any_element()
                } else {
                    dialog.into_any_element()
                }
            });
            div().size_full().child(content).children(dialog)
        }
    }

    fn overlay_structure(cx: &mut TestAppContext, open: bool, marked: bool) -> String {
        let (_overlay, window) = cx.add_window_view(|_, _| Overlay { open, marked });
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        format!(
            "{}\n{}",
            test::a11y_tree(&mut window),
            test::boxes(&mut window, &["content", "act", "dialog", "yes"])
        )
    }

    /// GPUI's dump leaves the two flags out, so each state's tree and boxes are the same marked or not: the wrappers
    /// kept every node, name and child, and every box.
    #[gpui::test]
    fn the_overlay_keeps_its_tree_and_boxes_in_each_state(cx: &mut TestAppContext) {
        for (name, open) in [("closed", false), ("open", true)] {
            let marked = overlay_structure(cx, open, true);
            assert_eq!(marked, overlay_structure(cx, open, false), "{name}");
            insta::assert_snapshot!(format!("structure_overlay_{name}"), marked);
        }
    }

    #[test]
    fn the_overlay_draws_as_it_was_in_each_state() {
        for open in [false, true] {
            let scene_of = |marked: bool| {
                SceneTest::new(Assets).draw(size(px(320.), px(240.)), move |_, cx| {
                    cx.new(|_| Overlay { open, marked })
                })
            };
            let marked = scene_of(true);
            assert_eq!(
                marked
                    .lines()
                    .filter(|line| line.starts_with("text"))
                    .count(),
                if open { 2 } else { 1 },
                "the content's button and, when open, the dialog's are drawn: {marked}"
            );
            assert_eq!(marked, scene_of(false));
        }
    }
}
