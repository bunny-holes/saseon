//! What assistive technology is told that GPUI's own elements cannot say.

use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, SharedString, Window,
};

/// Implements `Element` for a wrapper that hands the element in `$field` everything as it is (its id, its box, its
/// drawing, its role and its synthetic children) and writes one thing of its own on that element's node, after what the
/// element writes: `$mark`, given the wrapper and the node.
macro_rules! wraps_element {
    ($wrapper:ident, $field:tt, |$this:pat_param, $node:ident| $mark:expr) => {
        impl<E: Element> Element for $wrapper<E> {
            type RequestLayoutState = E::RequestLayoutState;
            type PrepaintState = E::PrepaintState;

            fn id(&self) -> Option<ElementId> {
                self.$field.id()
            }

            fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
                self.$field.source_location()
            }

            fn request_layout(
                &mut self,
                id: Option<&GlobalElementId>,
                inspector_id: Option<&InspectorElementId>,
                window: &mut Window,
                cx: &mut App,
            ) -> (LayoutId, Self::RequestLayoutState) {
                self.$field.request_layout(id, inspector_id, window, cx)
            }

            fn prepaint(
                &mut self,
                id: Option<&GlobalElementId>,
                inspector_id: Option<&InspectorElementId>,
                bounds: Bounds<Pixels>,
                request_layout: &mut Self::RequestLayoutState,
                window: &mut Window,
                cx: &mut App,
            ) -> Self::PrepaintState {
                self.$field
                    .prepaint(id, inspector_id, bounds, request_layout, window, cx)
            }

            fn paint(
                &mut self,
                id: Option<&GlobalElementId>,
                inspector_id: Option<&InspectorElementId>,
                bounds: Bounds<Pixels>,
                request_layout: &mut Self::RequestLayoutState,
                prepaint: &mut Self::PrepaintState,
                window: &mut Window,
                cx: &mut App,
            ) {
                self.$field.paint(
                    id,
                    inspector_id,
                    bounds,
                    request_layout,
                    prepaint,
                    window,
                    cx,
                );
            }

            fn a11y_role(&self) -> Option<accesskit::Role> {
                self.$field.a11y_role()
            }

            fn write_a11y_info(&self, $node: &mut accesskit::Node) {
                self.$field.write_a11y_info($node);
                let mark = |$this: &Self, $node: &mut accesskit::Node| $mark;
                mark(self, $node);
                #[cfg(any(test, feature = "test-support"))]
                crate::testing::note_marks(self.$field.id(), $node);
            }

            fn a11y_synthetic_children(
                &mut self,
                prepaint: &mut Self::PrepaintState,
                builder: &mut gpui::A11ySubtreeBuilder,
            ) {
                self.$field.a11y_synthetic_children(prepaint, builder);
            }
        }
    };
}

/// Reports the element it wraps as disabled to assistive technology. GPUI's div has no such property; a control
/// drawn before its action exists is reported this way.
///
/// The wrapped element needs an id and a role, or it is not in the accessibility tree and there is nothing to report.
pub struct Disabled<E>(E);

/// Wraps `element` so assistive technology reads it as disabled.
pub fn disabled<E: Element>(element: E) -> Disabled<E> {
    Disabled(element)
}

wraps_element!(Disabled, 0, |_, node| node.set_disabled());

/// Tells assistive technology that the dialog it wraps is modal: while it is open, the rest of the window cannot be
/// used. GPUI's div has no such property.
///
/// It is AccessKit's modal flag on the element's own node, written after everything the element writes, so the element
/// keeps its id, role, name, other properties and children, and stands and draws as it did.
pub struct Modal<E>(E);

/// Wraps `element` so assistive technology reads it as a modal dialog.
///
/// The element needs an id and the role of a dialog (`Role::Dialog` or `Role::AlertDialog`): without an id and a role
/// GPUI gives it no node, so there is nothing to mark, and the flag means nothing on other roles. It has to be the
/// element that has them, such as a div with `.id(…)` and `.role(…)`; a component (`RenderOnce`) or a view draws its
/// node inside itself, where the wrapper does not reach.
///
/// The flag says only that the dialog is modal. It does not hide what is behind the dialog from assistive technology on
/// every platform, and it does not keep focus or the pointer in the dialog: wrap what is behind in [`hidden_when`]
/// while the dialog is open, and keep focus in the dialog as the app does.
///
/// ```
/// # use gpui::{InteractiveElement as _, IntoElement, ParentElement as _, Role, div};
/// # use gpui::StatefulInteractiveElement as _;
/// use saseon::a11y::{hidden_when, modal};
///
/// # fn view(open: bool) -> impl IntoElement {
/// div()
///     .child(hidden_when(open, div().id("content").role(Role::Group).child("The window's content")))
///     .children(open.then(|| {
///         modal(div().id("confirm").role(Role::Dialog).aria_label("Remove this one?"))
///     }))
/// # }
/// ```
pub fn modal<E: IntoElement>(element: E) -> Modal<E::Element> {
    Modal(element.into_element())
}

wraps_element!(Modal, 0, |_, node| node.set_modal());

/// Takes the element it wraps, and everything inside it, out of what assistive technology is shown, when it is told
/// to: the content behind an open modal dialog, for one. GPUI's div has no such property.
///
/// It is AccessKit's hidden flag on the element's own node, written after everything the element writes, so the
/// element keeps its id, role, name, other properties and children in the tree, and stands and draws as it did. When it
/// is not told to hide, it writes nothing.
pub struct HiddenWhen<E> {
    hidden: bool,
    element: E,
}

/// Wraps `element` so assistive technology skips it and everything inside it while `hidden` is true. While `hidden` is
/// false the element is read as if it were not wrapped; a flag the element or a wrapper inside this one wrote stays.
///
/// The element needs an id and a role, such as a div with `.id(…)` and `.role(Role::Group)` around the content: without
/// them GPUI gives it no node, its children's nodes hang from the nearest node above it, and nothing is hidden. As with
/// [`modal`], a component or a view draws its node inside itself, where the wrapper does not reach.
///
/// The flag hides the element's descendants too, so a dialog that should stay readable must not be inside it: put the
/// dialog beside the hidden element, not in it. Like a web page's `aria-hidden`, it only changes what assistive
/// technology is shown: the element can still take focus and the pointer, which the app keeps out while it is hidden.
/// See [`modal`] for the two used together.
pub fn hidden_when<E: IntoElement>(hidden: bool, element: E) -> HiddenWhen<E::Element> {
    HiddenWhen {
        hidden,
        element: element.into_element(),
    }
}

wraps_element!(HiddenWhen, element, |wrapper, node| if wrapper.hidden {
    node.set_hidden();
});

/// Reads the element it wraps to assistive technology as static text, the way a screen reader reads a line on a web
/// page. GPUI's div puts no text in the accessibility tree, and neither do [`micro`](crate::text::micro) and
/// [`spaced_line`](crate::text::spaced_line), so a line drawn with them is skipped.
///
/// It is AccessKit's `Label` with the text as its value, as GPUI's own `Text` writes it: AccessKit names a `Label` by
/// its value on Windows and Linux, and macOS reads it as the value of static text. The wrapper takes no box of its own,
/// so the element stands and draws as it did.
pub struct StaticText<E> {
    id: ElementId,
    text: SharedString,
    element: E,
}

/// Wraps `element` so assistive technology reads `text` where it stands.
///
/// `text` is what the line says, which the element does not tell GPUI: the drawn words, in the case a sentence writes
/// them when the line is drawn in capitals (`micro("PORT")` says `"Port"`), or the parts of a line drawn in pieces as
/// one. `id` names the line among the ids around it, as any GPUI id does; two lines with one id are one node.
///
/// For an element that is text and nothing else. It gives the element its id and its role, so one that has its own,
/// such as a button, keeps them and is not wrapped.
///
/// ```
/// # use gpui::{IntoElement, ParentElement as _, div};
/// use saseon::a11y::static_text;
/// use saseon::text::micro;
///
/// # fn view() -> impl IntoElement {
/// div()
///     .child(static_text("port-name", "Port", micro("PORT")))
///     .child(static_text("no-devices", "No devices yet.", div().child("No devices yet.")))
/// # }
/// ```
pub fn static_text<E: IntoElement>(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    element: E,
) -> StaticText<E::Element> {
    StaticText {
        id: id.into(),
        text: text.into(),
        element: element.into_element(),
    }
}

impl<E: Element> Element for StaticText<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.element.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.element.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.element
            .prepaint(id, inspector_id, bounds, request_layout, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.paint(
            id,
            inspector_id,
            bounds,
            request_layout,
            prepaint,
            window,
            cx,
        );
    }

    fn a11y_role(&self) -> Option<accesskit::Role> {
        Some(accesskit::Role::Label)
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        node.set_value(self.text.to_string());
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Div, InteractiveElement, IntoElement, ParentElement, Render,
        Role, Stateful, StatefulInteractiveElement, Styled as _, TestAppContext, VisualTestContext,
        Window, div, px, size,
    };
    use serde_json::Value;

    use super::*;
    use crate::assets::Assets;
    use crate::testing::{self, SceneTest};
    use crate::text::micro;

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
            let name = micro("PORT").debug_selector(|| "name".to_owned());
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
            testing::a11y_tree(&mut window),
            testing::boxes(&mut window, &["notice", "name"])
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
            testing::a11y_tree(&mut window),
            testing::boxes(&mut window, &["content", "act", "dialog", "yes"])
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
