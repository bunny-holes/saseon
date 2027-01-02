//! Several lines a person types into: a note, a message, a description.

use gpui::{
    App, Entity, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, RenderOnce,
    Role, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _,
};
use gpui::{DefiniteLength, ElementId, FontWeight, StyleRefinement};
pub use gpui_base::input::TextareaState;
use gpui_base::{InputBase, StyledExt as _};

use super::dress;
use crate::draw::{self, Fade, focus_visible};
use crate::native_menu::NativeMenu;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, SANS};
use crate::{Disableable, Sizable, component::Size};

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
#[expect(
    clippy::struct_excessive_bools,
    reason = "GPUI Kit's builder keeps each switch as a field of its own"
)]
#[derive(IntoElement)]
pub struct Textarea {
    pub(super) state: Entity<TextareaState>,
    id: Option<ElementId>,
    size: Size,
    height: Option<DefiniteLength>,
    aria_label: Option<SharedString>,
    pub(super) disabled: bool,
    pub(super) readonly: bool,
    appearance: bool,
    bordered: bool,
    tab_index: isize,
    style: StyleRefinement,
    context_menu: Option<super::MenuBuilder>,
    paste: Option<super::PasteHandler>,
    token: Option<gpui_base::input::InlineTokenRenderer>,
    on_token_click: Option<gpui_base::input::InlineTokenClickListener>,
    on_token_hover: Option<gpui_base::input::InlineTokenHoverListener>,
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
            context_menu: None,
            paste: None,
            token: None,
            on_token_click: None,
            on_token_hover: None,
            readonly: false,
            appearance: true,
            bordered: true,
            tab_index: 0,
            style: StyleRefinement::default(),
        }
    }

    /// Draw each inline token with `render`, in place of an [`super::InputToken`], as GPUI Kit's.
    #[must_use]
    pub fn token<R: IntoElement>(
        mut self,
        render: impl Fn(&super::InlineTokenContext, &mut Window, &mut App) -> R + 'static,
    ) -> Self {
        self.token = Some(std::rc::Rc::new(move |token, window, cx| {
            render(token, window, cx).into_any_element()
        }));
        self
    }

    /// Call `listener` when an inline token is pressed, as GPUI Kit's.
    #[must_use]
    pub fn on_token_click(
        mut self,
        listener: impl Fn(&super::InlineTokenClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_token_click = Some(std::rc::Rc::new(listener));
        self
    }

    /// Call `listener` when the pointer comes onto an inline token or leaves it, as GPUI Kit's.
    #[must_use]
    pub fn on_token_hover(
        mut self,
        listener: impl Fn(&super::InlineTokenHoverEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_token_hover = Some(std::rc::Rc::new(listener));
        self
    }

    /// The menu a right press opens, a [`NativeMenu`] the system draws: `f` builds it from an empty one, in place of
    /// the text's own; [`super::default_context_menu`] adds those.
    #[must_use]
    pub fn context_menu(
        mut self,
        f: impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static,
    ) -> Self {
        self.context_menu = Some(std::rc::Rc::new(f));
        self
    }

    /// A stable id for the frame. Without one it is the state's.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// A height of its own, rather than the state's rows.
    #[must_use]
    pub fn h(mut self, height: impl Into<DefiniteLength>) -> Self {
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

impl Textarea {
    /// The name assistive technology reads, as [`Textarea::accessibility_label`] does: GPUI Kit's name for it.
    #[must_use]
    pub fn aria_label(self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label(label)
    }

    /// Whether the frame is drawn: its panel and its line. An [`super::InputGroup`] draws its own round it.
    #[must_use]
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    /// Whether the frame's line is drawn.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Text that can be chosen and copied, not changed.
    #[must_use]
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Where the text area stands in the tab order.
    #[must_use]
    pub fn tab_index(mut self, index: isize) -> Self {
        self.tab_index = index;
        self
    }
}

impl Textarea {
    /// Hear a paste before the text does, as GPUI Kit's: `handler` gets what the clipboard holds, an image for one, and
    /// returns whether it took it; what it does not take is pasted as text.
    #[must_use]
    pub fn on_paste(
        mut self,
        handler: impl Fn(&gpui::ClipboardItem, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.paste = Some(std::rc::Rc::new(handler));
        self
    }
}

impl gpui::Styled for Textarea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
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
        let token = self.token.unwrap_or_else(|| {
            std::rc::Rc::new(|token, _, _| super::InputToken::new(token).into_any_element())
        });
        let (on_token_click, on_token_hover) = (self.on_token_click, self.on_token_hover);
        state.update(cx, |state, cx| {
            state.set_disabled(self.disabled, cx);
            state.set_readonly(self.readonly, cx);
            state.install_token_presentation(Some(token), on_token_click, false);
            state.install_token_hover_presentation(on_token_hover);
        });
        saseon_kit::any_input::sync(state.clone(), window, cx);
        super::open_context_menu(&state, self.context_menu, cx);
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
        let shape = draw::Outline::current(cx, draw::Chamfer::Key, false);
        let id = self
            .id
            .unwrap_or_else(|| ("textarea", state.entity_id()).into());
        let selector = id.clone();
        let touched = super::touch::chosen(&id, &state, &theme, cx);
        let disabled = self.disabled;
        let paste = self.paste;
        InputBase::new(id)
            .semantic_owner(state.entity_id())
            .debug_selector(move || selector.to_string())
            .relative()
            .flex()
            .w_full()
            .when_some(self.height, gpui::Styled::h)
            .px(unit(if small { 8. } else { 12. }))
            .py(unit(if small { 4. } else { 8. }))
            .when(self.appearance, |frame| {
                frame.bg(theme.panel()).when(self.bordered, |frame| {
                    frame
                        .border_1()
                        .border_color(theme.field_edge(focused))
                        .rounded(shape.radius())
                })
            })
            .font_family(SANS)
            .font_weight(FontWeight::NORMAL)
            .text_size(unit(if small { 12. } else { 14. }))
            .line_height(unit(if small { 16. } else { 20. }))
            .text_color(theme.ink())
            .cursor_text()
            .when(disabled, |frame| frame.opacity(Fade::Disabled.share()))
            .refine_style(&self.style)
            .when_some(paste, |frame, paste| {
                frame.capture_action(move |_: &super::Paste, window, cx| {
                    let Some(item) = cx.read_from_clipboard() else {
                        return;
                    };
                    if paste(&item, window, cx) {
                        cx.stop_propagation();
                    }
                })
            })
            .when(keyboard && self.appearance && !theme.is_quiet(), |frame| {
                frame.child(shape.focus(theme.ring()))
            })
            .when(!disabled, |frame| {
                let state = state.clone();
                frame.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    state.update(cx, |state, cx| state.focus(window, cx));
                })
            })
            .child(div().flex_1().min_w_0().child(state))
            .children(touched)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext};

    use super::*;
    use crate::test::TestWindowExt as _;
    use gpui::px;

    /// The keys of the system the tests are built for, which the behaviour layer binds.
    const TEXT_END: &str = if cfg!(target_os = "macos") {
        "cmd-down"
    } else {
        "ctrl-end"
    };
    const PASTE: &str = if cfg!(target_os = "macos") {
        "cmd-v"
    } else {
        "ctrl-v"
    };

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

    crate::test::states!(Probe::new, (300., 120.), ["note"]);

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
        window.update(|window, cx| window.press(TEXT_END, cx));
        window.update(|window, cx| window.press("enter", cx));
        window.simulate_input("Third");
        window.run_until_parked();
        let text = probe.read_with(&window, |probe, cx| probe.note.read(cx).value().to_string());
        assert_eq!(text, "First line\nSecond line\nThird");
    }

    #[gpui::test]
    fn a_paste_handler_that_answers_true_keeps_the_text_out(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let seen = std::rc::Rc::new(std::cell::Cell::new(false));
        let caught = seen.clone();
        let (probe, mut window) = crate::test::open(cx, move |window, cx| {
            let note = cx.new(|cx| TextareaState::new(window, cx));
            Pasted { note, seen: caught }
        });
        window.update(|window, cx| window.press("tab", cx));
        window
            .update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("image".into())));
        window.update(|window, cx| window.press(PASTE, cx));
        window.run_until_parked();
        let text = probe.read_with(&window, |probe, cx| probe.note.read(cx).value().to_string());
        assert!(seen.get(), "the handler saw the paste");
        assert_eq!(text, "", "the handler took it");
    }

    struct Pasted {
        note: Entity<TextareaState>,
        seen: std::rc::Rc<std::cell::Cell<bool>>,
    }

    impl Render for Pasted {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let seen = self.seen.clone();
            Textarea::new(&self.note)
                .id("note")
                .on_paste(move |_, _, _| {
                    seen.set(true);
                    true
                })
        }
    }

    #[gpui::test]
    fn the_window_knows_the_focused_text_area(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        let nothing = window.update(crate::WindowExt::has_focused_input);
        assert!(!nothing, "nothing has the focus yet");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        let note = probe.read_with(&window, |probe, _| probe.note.clone());
        let focused = window.update(crate::WindowExt::focused_input);
        let focused = focused.expect("the text area has the focus");
        assert_eq!(focused.as_textarea(), Some(&note));
        let value = window.update(|_, cx| focused.value(cx).to_string());
        assert_eq!(value, "First line\nSecond line");
    }
}
