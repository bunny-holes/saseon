//! A one-time code a person types, a digit to a cell.

use gpui::{
    App, Entity, Focusable as _, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
pub use gpui_base::{OtpEvent, OtpState};

use crate::button::height;
use crate::draw::{Fade, Radius, focus_ring, focus_visible};
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::ActiveTheme as _;
use crate::theme::sized;
use crate::theme::unit;
use crate::{Disableable, Sizable, component::Size};

/// The size of a digit in a cell: 21px tall in 36, in saseon's lettering, to be read from where the code is typed.
const DIGIT: f32 = 30.;

/// GPUI Kit's `OtpInput` in saseon's lines, on the behaviour layer's: a row of square cells, as many as the
/// [`OtpState`]'s length, in [`Self::groups`] parted by a gap, each showing its digit in saseon's lettering, the mono
/// face in a small one (a dot when the state is masked), the cell to type into next lined in ink while it has the focus, with the caret. Digits fill it and
/// Backspace takes the last; the state says [`OtpEvent::Complete`] once the last cell is filled. It is read as a text
/// input named "Code" unless told, with the code as its value (none when masked).
#[derive(IntoElement)]
pub struct OtpInput {
    state: Entity<OtpState>,
    groups: usize,
    size: Size,
    aria_label: Option<SharedString>,
    disabled: bool,
}

impl OtpInput {
    /// The cells of `state`.
    pub fn new(state: &Entity<OtpState>) -> Self {
        Self {
            state: state.clone(),
            groups: 1,
            size: Size::Medium,
            aria_label: None,
            disabled: false,
        }
    }

    /// Part the cells into `n` groups of the same count, a gap between them.
    #[must_use]
    pub fn groups(mut self, n: usize) -> Self {
        self.groups = n.max(1);
        self
    }

    /// Name it for assistive technology: "Code" unless told.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl Sizable for OtpInput {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Disableable for OtpInput {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for OtpInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        saseon_kit::any_input::sync(self.state.clone(), window, cx);
        let theme = *cx.theme();
        let (value, length, masked, caret, focus) = {
            let state = self.state.read(cx);
            (
                state.value().clone(),
                state.len(),
                state.is_masked(),
                state.cursor_visible(cx),
                state.focus_handle(cx),
            )
        };
        // The behaviour layer's state makes a handle that Tab passes by: a code is typed after Tab like any field.
        let focus = focus.tab_stop(!self.disabled);
        let focused = focus.is_focused(window);
        let keyboard = focus_visible(&focus, window);
        let side = height(self.size);
        let digits: Vec<char> = value.chars().collect();
        let at = digits.len().min(length.saturating_sub(1));
        let per_group = length.div_ceil(self.groups).max(1);
        let cell = |ix: usize| {
            let current = focused && ix == at && !self.disabled;
            let shown = digits
                .get(ix)
                .map(|digit| if masked { '•' } else { *digit });
            div()
                .relative()
                .size(sized(self.size, side))
                .flex()
                .items_center()
                .justify_center()
                .bg(theme.panel())
                .rounded(crate::draw::Radius::Key)
                .border_1()
                .border_color(if current { theme.ring() } else { theme.hair() })
                .map(|cell| {
                    if side < 36. {
                        cell.step(Step::Value)
                    } else {
                        cell.step(Step::Figure).text_size(unit(DIGIT))
                    }
                })
                .text_color(theme.ink())
                .children(shown.map(String::from))
                .when(current && caret && shown.is_none(), |cell| {
                    cell.child(
                        div()
                            .w(px(1.))
                            .h(sized(self.size, side * 0.5))
                            .bg(theme.ink()),
                    )
                })
                .when(current && keyboard, |cell| {
                    cell.child(focus_ring(Radius::Key, theme.ring()))
                })
        };
        let groups: Vec<_> = (0..length)
            .collect::<Vec<_>>()
            .chunks(per_group)
            .map(|chunk| {
                div()
                    .flex()
                    .gap(unit(4.))
                    .children(chunk.iter().map(|&ix| cell(ix)))
            })
            .collect();
        let name = self.aria_label.unwrap_or_else(|| "Code".into());
        div()
            .id(("otp", self.state.entity_id()))
            .role(Role::TextInput)
            .aria_label(name)
            .when(!masked, |field| field.aria_value(value.clone()))
            .child(
                gpui_base::OtpInput::new(&self.state)
                    .disabled(self.disabled)
                    .flex()
                    .gap(unit(12.))
                    .when(self.disabled, |field| field.opacity(Fade::Disabled.share()))
                    .children(groups),
            )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext};

    use super::*;
    use crate::test::TestWindowExt as _;

    struct Probe {
        code: Entity<OtpState>,
        complete: bool,
    }

    impl Probe {
        fn new(value: &'static str, window: &mut Window, cx: &mut Context<Self>) -> Self {
            let code = cx.new(|cx| OtpState::new(6, window, cx).default_value(value));
            cx.subscribe(&code, |probe: &mut Self, _, event: &OtpEvent, _| {
                if *event == OtpEvent::Complete {
                    probe.complete = true;
                }
            })
            .detach();
            Self {
                code,
                complete: false,
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().p(px(8.)).size_full().bg(cx.theme().ground()).child(
                div()
                    .debug_selector(|| "code".to_owned())
                    .child(OtpInput::new(&self.code).groups(2)),
            )
        }
    }

    crate::test::states!(
        |window, cx| Probe::new("123", window, cx),
        (300., 60.),
        ["code"]
    );

    #[gpui::test]
    fn digits_fill_it_and_backspace_takes_the_last(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, |window, cx| Probe::new("", window, cx));
        window.update(|window, cx| window.press("tab", cx));
        for key in ["1", "2", "x", "3", "backspace", "4", "5", "6"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        assert!(!probe.read_with(&window, |probe, _| probe.complete));
        window.update(|window, cx| window.press("7", cx));
        window.update(|window, cx| window.press("8", cx));
        window.run_until_parked();
        let value = probe.read_with(&window, |probe, cx| probe.code.read(cx).value().to_string());
        assert_eq!(value, "124567", "no more than six");
        assert!(probe.read_with(&window, |probe, _| probe.complete));
        let tree = crate::test::a11y_tree(&mut window);
        assert!(tree.contains("TextInput \"Code\""), "{tree}");
    }
}
