//! The examples of [`saseon::form::Form`].

use saseon::button::{Button, ButtonVariants as _};
use saseon::form::{field, h_form, v_form};
use saseon::input::{Input, InputState};
use saseon::{
    AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Styled as _,
    Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["form", "horizontal"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "next_field"), ("Shift-Tab", "previous_field")];

/// The fields' text.
pub(super) struct Fields {
    name: Entity<InputState>,
    mail: Entity<InputState>,
}

/// The fields, made the first time they are drawn: an input's state needs the window.
pub(super) fn prepare(_: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let name = cx.new(|cx| InputState::new(window, cx).placeholder("Ann Lee"));
    let mail = cx.new(|cx| InputState::new(window, cx).default_value("ann@"));
    demo.held = Some(cx.new(|_| Fields { name, mail }).into_any());
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let Some(fields) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<Fields>().ok())
    else {
        return div().into_any_element();
    };
    let fields = fields.read(cx);
    let form = if example == "horizontal" {
        h_form().label_width(px(96.))
    } else {
        v_form()
    };
    div()
        .w_full()
        .max_w(px(420.))
        .child(
            form.child(
                field()
                    .label("Name")
                    .required(true)
                    .child(Input::new(&fields.name).accessibility_label("Name")),
            )
            .child(
                field()
                    .label("Mail")
                    .error("A mail address has a domain after the @.")
                    .child(Input::new(&fields.mail).accessibility_label("Mail")),
            )
            .footer(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(Button::new("cancel").label("Cancel").on_click(|_, _, _| {}))
                    .child(
                        Button::new("save")
                            .label("Save")
                            .plate()
                            .on_click(|_, _, _| {}),
                    ),
            ),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    /// The line of the text input named `name`.
    fn input(window: &mut saseon::VisualTestContext, name: &str) -> String {
        let tree = saseon::test::a11y_tree(window);
        tree.lines()
            .find(|line| line.contains(&format!("TextInput \"{name}\"")))
            .unwrap_or_else(|| panic!("no input named {name} in\n{tree}"))
            .to_owned()
    }

    #[saseon::test]
    fn tab_goes_from_field_to_field(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Form, "form");
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(input(&mut window, "Mail").contains("focused"));
        window.update(|window, cx| window.press("shift-tab", cx));
        window.run_until_parked();
        assert!(input(&mut window, "Name").contains("focused"));
    }
}
