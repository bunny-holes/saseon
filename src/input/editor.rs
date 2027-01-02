//! Source code a person writes: the behaviour layer's code editor, with its line numbers, its indents and its
//! languages' colours, framed as saseon frames a field.

use gpui::{
    App, ElementId, Entity, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _,
    Pixels, RenderOnce, Role, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _,
};
use gpui_base::InputBase;
pub use gpui_base::input::EditorState;

use super::{GutterStyle, dress};
use crate::Disableable;
use crate::draw::{self, Fade, focus_visible};
use crate::native_menu::NativeMenu;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::ActiveTheme as _;
use gpui_base::StyledExt as _;

/// GPUI Kit's `Editor` in saseon's lines: source code in the monospace face, the line numbers in a gutter, the line the
/// caret is on a shade darker, framed as an [`super::Input`] is, a hair line round it that turns ink while it has the
/// focus, drawn from an [`EditorState`] the app holds. The state says the language, how long a tab is, whether lines
/// wrap and whether line numbers show; it is read as a multi-line text input named by its placeholder unless told.
///
/// ```ignore
/// let code = cx.new(|cx| EditorState::new(window, cx).language("rust").line_number(true));
/// // In `render`:
/// Editor::new(&code).h(px(240.))
/// ```
#[derive(IntoElement)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one switch for each of GPUI Kit's builders"
)]
pub struct Editor {
    state: Entity<EditorState>,
    id: Option<ElementId>,
    height: Option<Pixels>,
    aria_label: Option<SharedString>,
    bordered: bool,
    appearance: bool,
    disabled: bool,
    gutter: Option<GutterStyle>,
    context_menu: Option<super::MenuBuilder>,
    readonly: bool,
    paste: Option<super::PasteHandler>,
    style: gpui::StyleRefinement,
}

impl Editor {
    /// The editor that draws `state`.
    pub fn new(state: &Entity<EditorState>) -> Self {
        Self {
            state: state.clone(),
            id: None,
            height: None,
            aria_label: None,
            bordered: true,
            appearance: true,
            disabled: false,
            context_menu: None,
            gutter: None,
            readonly: false,
            paste: None,
            style: gpui::StyleRefinement::default(),
        }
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

    /// How tall it is; without a height it takes the state's rows.
    #[must_use]
    pub fn h(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Whether it is drawn with its line round it; off where something round it draws one already.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Whether it is drawn with its fill and its line, as GPUI Kit's `appearance`: off where what holds it draws both.
    #[must_use]
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    /// GPUI Kit's name for [`Self::accessibility_label`].
    #[must_use]
    pub fn aria_label(self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label(label)
    }

    /// Name it for assistive technology. Without one the placeholder names it.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl Editor {
    /// How the line numbers are drawn: what `style` sets of their gap, colours, face and size, over saseon's muted
    /// numbers and the current line's in ink. Given again, it adds to what was given before.
    #[must_use]
    pub fn gutter_style(mut self, style: GutterStyle) -> Self {
        self.gutter.get_or_insert_default().apply_overrides(style);
        self
    }
}

impl Editor {
    /// Whether its text can be read and chosen but not changed, as GPUI Kit's.
    #[must_use]
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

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

/// As GPUI Kit's, what the app styles is laid over the frame: its size, its face and the size of its text.
impl gpui::Styled for Editor {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl Disableable for Editor {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Editor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let state = self.state;
        state.update(cx, |state, cx| {
            state.set_disabled(self.disabled, cx);
            state.set_readonly(self.readonly, cx);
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
        state.update(cx, |state, _| {
            state.set_editor_style(gpui_base::input::InputEditorStyle {
                editor_active_line: Some(theme.panel2()),
                editor_gutter_background: Some(theme.panel()),
                ..super::editor_style(&theme)
            });
        });
        let focused = focus.is_focused(window);
        let keyboard = focus_visible(&focus, window);
        let shape = draw::Outline::current(cx, draw::Chamfer::Key, false);
        let id = self
            .id
            .unwrap_or_else(|| ("editor", state.entity_id()).into());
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
            .when(self.appearance, |frame| frame.bg(theme.panel()))
            .when(self.bordered && self.appearance, |frame| {
                frame
                    .border_1()
                    .border_color(theme.field_edge(focused))
                    .rounded(shape.radius())
            })
            .step(Step::Mono)
            .text_color(theme.ink())
            .cursor_text()
            .when(disabled, |frame| frame.fade(Fade::Disabled))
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
            .when(keyboard && !theme.is_quiet(), |frame| {
                frame.child(shape.focus(theme.ring()))
            })
            .when(!disabled, |frame| {
                let state = state.clone();
                frame.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    state.update(cx, |state, cx| state.focus(window, cx));
                })
            })
            .child(div().flex_1().min_w_0().child(match self.gutter {
                Some(style) => {
                    let mut gutter = GutterStyle::default()
                        .with_line_number_color(theme.muted())
                        .with_active_line_number_color(theme.ink());
                    gutter.apply_overrides(style);
                    gpui_base::input::Editor::new(&state)
                        .with_line_number_renderer(gutter)
                        .into_any_element()
                }
                None => gpui_base::input::Editor::new(&state).into_any_element(),
            }))
            .children(touched)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, px};

    use super::*;

    struct Probe {
        code: Entity<EditorState>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .size_full()
                .bg(cx.theme().ground())
                .child(Editor::new(&self.code).id("code").h(px(120.)))
        }
    }

    fn probe(window: &mut Window, cx: &mut Context<Probe>) -> Probe {
        let code = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(true)
                .default_value("fn main() {\n    println!(\"hello\");\n}\n")
        });
        Probe { code }
    }

    crate::test::states!(probe, (360., 140.), ["code"]);
}
