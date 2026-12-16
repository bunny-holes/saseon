//! Several lines a person types into: a note, a message, a description.

use gpui::{
    App, Entity, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Pixels,
    RenderOnce, Role, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui::{ElementId, FontWeight};
use gpui_base::InputBase;
pub use gpui_base::input::TextareaState;

use super::dress;
use crate::draw::{self, focus_ring, focus_visible};
use crate::theme::{ActiveTheme as _, SANS};
use crate::{Disableable, Sizable, Size};

/// GPUI Kit's `Textarea` in saseon's lines: several lines to type into, framed as an [`super::Input`] is, a hair line
/// round it that turns ink while it has the focus, drawn from a [`TextareaState`] the app holds. The state says how
/// many lines it shows (`rows`, or `auto_grow` between two counts) and whether long lines wrap (`soft_wrap`); Return
/// starts a new line. It is read as a multi-line text input named by its placeholder unless told.
///
/// ```ignore
/// let note = cx.new(|cx| TextareaState::new(window, cx).rows(4).placeholder("A note"));
/// // In `render`:
/// Textarea::new(&note)
/// ```
#[derive(IntoElement)]
pub struct Textarea {
    state: Entity<TextareaState>,
    id: Option<ElementId>,
    size: Size,
    height: Option<Pixels>,
    aria_label: Option<SharedString>,
    disabled: bool,
}

impl Textarea {
    /// The text area that draws `state`.
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state: state.clone(),
            id: None,
            size: Size::Medium,
            height: None,
            aria_label: None,
            disabled: false,
        }
    }

    /// A stable id for the frame. Without one it is the state's.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// A height of its own, rather than the state's rows.
    #[must_use]
    pub fn h(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Name it for assistive technology. Without one the placeholder names it.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl Sizable for Textarea {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Disableable for Textarea {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let state = self.state;
        state.update(cx, |state, cx| state.set_disabled(self.disabled, cx));
        let focus = dress(
            &state,
            Role::MultilineTextInput,
            self.aria_label,
            &theme,
            cx,
        );
        let small = matches!(self.size, Size::Small | Size::XSmall);
        let focused = focus.is_focused(window);
        let keyboard = focus_visible(&focus, window);
        let id = self
            .id
            .unwrap_or_else(|| ("textarea", state.entity_id()).into());
        let selector = id.clone();
        let disabled = self.disabled;
        InputBase::new(id)
            .semantic_owner(state.entity_id())
            .debug_selector(move || selector.to_string())
            .relative()
            .flex()
            .w_full()
            .when_some(self.height, |frame, height| frame.h(height))
            .px(px(if small { 8. } else { 12. }))
            .py(px(if small { 4. } else { 8. }))
            .bg(theme.panel())
            .border_1()
            .border_color(if focused { theme.ink() } else { theme.hair() })
            .font_family(SANS)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(if small { 12. } else { 14. }))
            .line_height(px(if small { 16. } else { 20. }))
            .text_color(theme.ink())
            .cursor_text()
            .when(disabled, |frame| frame.opacity(0.45))
            .when(keyboard, |frame| {
                frame.child(focus_ring(draw::Cut::default(), theme.ring()))
            })
            .when(!disabled, |frame| {
                let state = state.clone();
                frame.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    state.update(cx, |state, cx| state.focus(window, cx));
                })
            })
            .child(div().flex_1().min_w_0().child(state))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext};

    use super::*;
    use crate::test::TestWindowExt as _;

    struct Probe {
        note: Entity<TextareaState>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let note = cx.new(|cx| {
                TextareaState::new(window, cx)
                    .rows(3)
                    .placeholder("A note")
                    .default_value("First line\nSecond line")
            });
            Self { note }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .w(px(280.))
                .size_full()
                .bg(cx.theme().ground())
                .child(Textarea::new(&self.note).id("note"))
        }
    }

    crate::test::states!(|window, cx| Probe::new(window, cx), (300., 120.), ["note"]);

    #[gpui::test]
    fn return_starts_a_new_line(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("cmd-down", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.simulate_input("Third");
        window.run_until_parked();
        let text = probe.read_with(&window, |probe, cx| probe.note.read(cx).value().to_string());
        assert_eq!(text, "First line\nSecond line\nThird");
    }
}
