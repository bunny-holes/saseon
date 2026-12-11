//! What assistive technology is told that GPUI's own elements cannot say.

use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, SharedString, Window,
};

/// Reports the element it wraps as disabled to assistive technology. GPUI's div has no such property; a control
/// drawn before its action exists is reported this way.
///
/// The wrapped element needs an id and a role, or it is not in the accessibility tree and there is nothing to report.
pub struct Disabled<E>(E);

/// Wraps `element` so assistive technology reads it as disabled.
pub fn disabled<E: Element>(element: E) -> Disabled<E> {
    Disabled(element)
}

impl<E: Element> Element for Disabled<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.0.id()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.0.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.0.request_layout(id, inspector_id, window, cx)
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
        self.0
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
        self.0.paint(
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
        self.0.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.0.write_a11y_info(node);
        node.set_disabled();
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut gpui::A11ySubtreeBuilder,
    ) {
        self.0.a11y_synthetic_children(prepaint, builder);
    }
}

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
        AppContext as _, Context, InteractiveElement, IntoElement, ParentElement, Render, Role,
        StatefulInteractiveElement, Styled as _, TestAppContext, VisualTestContext, Window, div,
        px, size,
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
}
