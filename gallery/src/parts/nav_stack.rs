//! The examples of the navigation stack.

use saseon::button::Button;
use saseon::nav_stack::{NavMotion, NavStack, NavStackState};
use saseon::{ActiveTheme as _, StyledExt as _, styled::ThemeStyled as _, text::Step};
use saseon::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, WeakEntity, Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["pages"];

/// The keys the page lists: those of the buttons that go on and back.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 1] = [("Tab", "focus")];

/// The pages a settings window goes through.
const PAGES: [&str; 3] = ["Network", "Display", "Sound"];

/// The stack, with its first page, made the first time it is drawn.
pub(super) fn prepare(_: &str, demo: &mut Demo, _: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let stack = cx.new(|_| NavStackState::new());
    let first = cx.new(|_| Settings {
        stack: stack.downgrade(),
    });
    stack.update(cx, |stack, cx| stack.push(first, NavMotion::Immediate, cx));
    demo.held = Some(stack.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let Some(stack) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<NavStackState>().ok())
    else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .max_w(px(320.))
        .h(px(200.))
        .border_1()
        .border_color(cx.theme().hair())
        .child(NavStack::new(&stack).size_full())
        .into_any_element()
}

/// The first page: a button for each page further on.
struct Settings {
    stack: WeakEntity<NavStackState>,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .size_full()
            .p(px(16.))
            .v_flex()
            .gap(px(8.))
            .child(
                div()
                    .step(Step::Title)
                    .text_color(theme.ink())
                    .child("Settings"),
            )
            .children(PAGES.into_iter().map(|name| {
                let stack = self.stack.clone();
                Button::new(name).label(name).on_click(move |_, _, cx| {
                    let stack = stack.clone();
                    let page = cx.new(|_| Detail {
                        name: name.into(),
                        stack: stack.clone(),
                    });
                    let _ = stack.update(cx, |stack, cx| stack.push(page, NavMotion::Animated, cx));
                })
            }))
    }
}

/// A page further on, with the way back.
struct Detail {
    name: SharedString,
    stack: WeakEntity<NavStackState>,
}

impl Render for Detail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let stack = self.stack.clone();
        div()
            .size_full()
            .p(px(16.))
            .v_flex()
            .gap(px(8.))
            .child(Button::new("back").label("Back").on_click(move |_, _, cx| {
                let _ = stack.update(cx, |stack, cx| stack.pop(NavMotion::Animated, cx));
            }))
            .child(
                div()
                    .step(Step::Title)
                    .text_color(theme.ink())
                    .child(self.name.clone()),
            )
            .child(
                div()
                    .step(Step::Body)
                    .text_color(theme.muted())
                    .child(format!("What {} does.", self.name.to_lowercase())),
            )
    }
}
