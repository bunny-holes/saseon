//! A number a person types, or steps up and down.

use gpui::FontWeight;
use gpui::{
    App, Entity, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px, svg,
};
pub use gpui_base::input::{NumberInputEvent, NumberStep};

use super::{InputState, dress};
use crate::button::height;
use crate::draw::{self, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::styled::StyledExt as _;
use crate::theme::{ActiveTheme as _, SANS};
use crate::{Disableable, Sizable, component::Size};

/// GPUI Kit's `NumberInput` in saseon's lines, on the behaviour layer's spin button: an [`super::Input`]'s frame with a
/// minus at its start and a plus at its end that step the number, kept between the state's `min` and `max`, by its
/// `step`. Up and Down step it from the keyboard; a button that cannot move the number is dimmed. It is read as a spin
/// button with its value and its range.
///
/// ```ignore
/// let count = cx.new(|cx| InputState::new(window, cx).default_value("1").min(0.).max(10.).step(1.));
/// // In `render`:
/// NumberInput::new(&count).accessibility_label("Copies")
/// ```
#[derive(IntoElement)]
pub struct NumberInput {
    state: Entity<InputState>,
    size: Size,
    aria_label: Option<SharedString>,
    stepper: bool,
    disabled: bool,
    style: gpui::StyleRefinement,
}

impl NumberInput {
    /// The number input that draws `state`.
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            size: Size::Medium,
            aria_label: None,
            stepper: true,
            disabled: false,
            style: gpui::StyleRefinement::default(),
        }
    }

    /// Name it for assistive technology. Without one the placeholder names it.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Whether the minus and the plus are drawn, as they are unless told.
    #[must_use]
    pub fn stepper(mut self, stepper: bool) -> Self {
        self.stepper = stepper;
        self
    }
}

impl Sizable for NumberInput {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Disableable for NumberInput {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for NumberInput {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let state = self.state;
        state.update(cx, |state, cx| state.set_disabled(self.disabled, cx));
        let name = self.aria_label.clone();
        let focus = dress(&state, Role::TextInput, self.aria_label, &theme, cx);
        let height = height(self.size);
        let small = height < 36.;
        let focused = focus.is_focused(window);
        let keyboard = focus_visible(&focus, window);
        let side = height - 2.;
        let step = move |button: gpui_base::Button, icon: IconName, name: &'static str| {
            button
                .accessibility_label(name)
                .flex()
                .items_center()
                .justify_center()
                .size(px(side))
                .cursor_pointer()
                .hover(move |style| style.bg(theme.panel2()))
                .styles(|styles| styles.disabled(|style| style.opacity(0.45)))
                .child(
                    svg()
                        .path(icon.path())
                        .size(px(16.))
                        .text_color(theme.ink()),
                )
        };
        gpui_base::NumberInput::new(&state)
            .disabled(self.disabled)
            .stepper(self.stepper)
            .when_some(name, gpui_base::NumberInput::accessibility_label)
            .decrement_button(move |button| step(button, IconName::Minus, "Decrease"))
            .increment_button(move |button| step(button, IconName::Plus, "Increase"))
            .input(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .px(px(if small { 4. } else { 8. }))
                    .child(state.clone()),
            )
            .relative()
            .w_full()
            .h(px(height))
            .bg(theme.panel())
            .border_1()
            .border_color(if focused { theme.ink() } else { theme.hair() })
            .font_family(SANS)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(if small { 12. } else { 14. }))
            .line_height(px(if small { 16. } else { 20. }))
            .text_color(theme.ink())
            .refine_style(&self.style)
            .when(self.disabled, |frame| frame.opacity(0.45))
            .when(keyboard, |frame| {
                frame.child(focus_ring(draw::Cut::default(), theme.ring()))
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Modifiers, Render, TestAppContext};

    use super::*;
    use crate::test::TestWindowExt as _;

    struct Probe {
        copies: Entity<InputState>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let copies = cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value("9")
                    .min(0.)
                    .max(10.)
                    .step(1.)
            });
            Self { copies }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .w(px(200.))
                .size_full()
                .bg(cx.theme().ground())
                .child(
                    div()
                        .debug_selector(|| "copies".to_owned())
                        .child(NumberInput::new(&self.copies).accessibility_label("Copies")),
                )
        }
    }

    crate::test::states!(Probe::new, (220., 60.), ["copies"]);

    #[gpui::test]
    fn up_and_the_plus_step_it_and_stop_at_the_max(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        let value = |window: &mut gpui::VisualTestContext| {
            probe.read_with(window, |probe, cx| {
                probe.copies.read(cx).value().to_string()
            })
        };
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert_eq!(value(&mut window), "8");
        let bounds = window.debug_bounds("copies").expect("drawn");
        let plus = gpui::point(bounds.right() - px(10.), bounds.center().y);
        window.simulate_click(plus, Modifiers::none());
        window.simulate_click(plus, Modifiers::none());
        window.simulate_click(plus, Modifiers::none());
        window.run_until_parked();
        assert_eq!(value(&mut window), "10", "kept at the max");
        let tree = crate::test::a11y_tree(&mut window);
        assert!(tree.contains("SpinButton \"Copies\""), "{tree}");
    }
}
