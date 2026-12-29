//! The examples of [`Stepper`].

use saseon::stepper::{Stepper, StepperItem};
use saseon::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Styled as _, Window,
    div, px,
};
use saseon::{IconName, Sizable as _};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["stepper", "vertical"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "next_step"), ("Return Space", "go_to_step")];

/// The step at hand, made the first time it is drawn.
pub(super) fn prepare(_: &str, demo: &mut Demo, _: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_none() {
        demo.held = Some(cx.new(|_| 1_usize).into_any());
    }
}

fn steps() -> [StepperItem; 4] {
    [
        StepperItem::new()
            .accessibility_label("Account")
            .child("Account"),
        StepperItem::new().accessibility_label("Plan").child("Plan"),
        StepperItem::new()
            .accessibility_label("Payment")
            .child("Payment"),
        StepperItem::new()
            .icon(IconName::Check)
            .accessibility_label("Done")
            .child("Done"),
    ]
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let Some(at) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<usize>().ok())
    else {
        return div().into_any_element();
    };
    let selected = *at.read(cx);
    let page = cx.entity();
    let go = move |step: &usize, _: &mut Window, cx: &mut saseon::App| {
        at.update(cx, |at: &mut usize, _| *at = *step);
        page.update(cx, |_, cx| cx.notify());
    };
    let stepper = Stepper::new("checkout")
        .selected_index(selected)
        .items(steps())
        .on_click(go);
    if example == "vertical" {
        div()
            .w(px(240.))
            .child(stepper.vertical().small())
            .into_any_element()
    } else {
        div()
            .w_full()
            .max_w(px(520.))
            .child(stepper)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn tab_reaches_a_step_and_space_goes_to_it(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Stepper, "stepper");
        for _ in 0..3 {
            window.update(|window, cx| window.press("tab", cx));
        }
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Payment").contains("selected=true"));
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Done").contains("selected=true"));
    }
}
