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
                #[cfg(feature = "test-support")]
                crate::marks::note_marks(self.$field.id(), $node);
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

/// Exposes the selection mode of a list or grid on its existing accessibility node.
pub struct Multiselectable<E> {
    multiple: bool,
    element: E,
}

/// Mark a list or grid as supporting multiple selection when the control allows it.
pub fn multiselectable<E: IntoElement>(multiple: bool, element: E) -> Multiselectable<E::Element> {
    Multiselectable {
        multiple,
        element: element.into_element(),
    }
}

wraps_element!(
    Multiselectable,
    element,
    |wrapper, node| if wrapper.multiple {
        node.set_multiselectable();
    }
);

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
/// use saseon_core::a11y::{hidden_when, modal};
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

/// Gives the element it wraps the words assistive technology reads as its value, in place of the number it says: a
/// slider's `1:05 of 3:20`. GPUI's div writes them with `aria_value`; this writes them on an element drawn by another
/// part, such as the behaviour layer's slider rendered by the part that draws it, after what that element writes.
pub struct ValueText<E> {
    text: Option<SharedString>,
    element: E,
}

/// Wraps `element` so assistive technology reads `text` as its value. With no text the element is read as it is.
///
/// The element needs an id and a role of its own, as [`hidden_when`]'s does.
pub fn value_text<E: IntoElement>(text: Option<SharedString>, element: E) -> ValueText<E::Element> {
    ValueText {
        text,
        element: element.into_element(),
    }
}

wraps_element!(
    ValueText,
    element,
    |wrapper, node| if let Some(text) = &wrapper.text {
        node.set_value(text.to_string());
    }
);

/// Reads the element it wraps to assistive technology as static text, the way a screen reader reads a line on a web
/// page. GPUI's div puts no text in the accessibility tree, and neither does saseon's `Label`, so a line
/// drawn with them is skipped.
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
/// them when the line is drawn in capitals (`Label::micro("PORT")` says `"Port"`), or the parts of a line drawn in pieces as
/// one. `id` names the line among the ids around it, as any GPUI id does; two lines with one id are one node.
///
/// For an element that is text and nothing else. It gives the element its id and its role, so one that has its own,
/// such as a button, keeps them and is not wrapped.
///
/// ```
/// # use gpui::{IntoElement, ParentElement as _, div};
/// use saseon_core::a11y::static_text;
///
/// # fn view() -> impl IntoElement {
/// div()
///     .child(static_text("port-name", "Port", div().child("PORT")))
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
