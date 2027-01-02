//! A key, or keys pressed together, as a hint beside what they do.

use gpui::{
    Action, App, ElementId, FocusHandle, InteractiveElement as _, IntoElement, Keystroke,
    OperatingSystem, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div,
    prelude::FluentBuilder as _,
};

use gpui_base::StyledExt as _;

use crate::a11y::static_text;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Tone};

/// How tall the key's box is, and how narrow it may be.
const SIDE: f32 = 20.;

/// GPUI Kit's `Kbd` in saseon's lines: a keystroke written as the system writes it (`⇧⌘P` on macOS, `Shift+Win+P`
/// elsewhere) in the mono face, muted, in a square box filled with `panel2` and edged with the hair; with
/// [`Self::outline`] the box is only the line. [`Self::label`] shows words as they are, for a hint that is not one
/// keystroke (`Esc`, `↑↓`), and [`Self::appearance`] off draws the words alone. It takes no focus, and is read as the
/// words it shows.
///
/// ```
/// use saseon::{IntoElement, Keystroke};
/// use saseon::kbd::Kbd;
///
/// # fn view() -> impl IntoElement {
/// Kbd::new(Keystroke::parse("cmd-k").expect("a keystroke"))
/// # }
/// ```
#[derive(IntoElement, Clone, Debug)]
pub struct Kbd {
    stroke: Keystroke,
    label: Option<SharedString>,
    appearance: bool,
    outline: bool,
    style: gpui::StyleRefinement,
}

impl From<Keystroke> for Kbd {
    fn from(stroke: Keystroke) -> Self {
        Self::new(stroke)
    }
}

impl Kbd {
    /// The keystroke `stroke`, written for the system the app runs on.
    pub fn new(stroke: Keystroke) -> Self {
        Self {
            stroke,
            label: None,
            appearance: true,
            outline: false,
            style: gpui::StyleRefinement::default(),
        }
    }

    /// Words shown as they are, for a hint that is not one keystroke: `Esc`, `⌘1–9`, `↑↓`, `Enter / Tab`.
    pub fn label(label: impl Into<SharedString>) -> Self {
        Self {
            label: Some(label.into()),
            ..Self::new(Keystroke::default())
        }
    }

    /// Whether it is drawn in its box, as it is unless told: without, the words stand alone.
    #[must_use]
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    /// Draws the box as its line alone, with no fill.
    #[must_use]
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    /// The first keystroke bound to `action`, in `context` when one is given, as the window would run it.
    pub fn binding_for_action(
        action: &dyn Action,
        context: Option<&str>,
        window: &Window,
    ) -> Option<Self> {
        saseon_kit::kbd::binding_for_action(action, context, window).map(Self::new)
    }

    /// The first keystroke bound to `action` where `focus_handle` is, found in the frame drawn last.
    pub fn binding_for_action_in(
        action: &dyn Action,
        focus_handle: &FocusHandle,
        window: &Window,
    ) -> Option<Self> {
        saseon_kit::kbd::binding_for_action_in(action, focus_handle, window).map(Self::new)
    }

    /// The first keystroke bound to `action` with no key context, which runs wherever the focus is.
    pub fn global_binding_for_action(action: &dyn Action, window: &Window) -> Option<Self> {
        saseon_kit::kbd::global_binding_for_action(action, window).map(Self::new)
    }

    /// `key` as `os` writes it: GPUI Kit's `format`, given the system rather than taking the build's.
    pub fn format(key: &Keystroke, os: OperatingSystem) -> String {
        saseon_kit::kbd::format(key, os)
    }

    /// The words it shows on `os`.
    fn text(&self, os: OperatingSystem) -> SharedString {
        match &self.label {
            Some(label) => label.clone(),
            None => Self::format(&self.stroke, os).into(),
        }
    }
}

/// Its style over saseon's, as GPUI Kit's `Kbd` takes one: the colour of its words.
impl gpui::Styled for Kbd {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let text = self.text(saseon_core::title_bar::system(cx));
        let shown = div()
            .debug_selector(|| format!("kbd: {text}"))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .step(Step::Mono)
            .whitespace_nowrap()
            .tone(Tone::Muted, &theme)
            .when(self.appearance, |key| {
                key.h(unit(SIDE))
                    .min_w(unit(SIDE))
                    .pad_x(Space::Tight)
                    .border_1()
                    .when(theme.is_quiet(), |key| key.rounded(unit(4.)))
                    .border_color(theme.hair())
                    .when(!self.outline, |key| key.fill(Fill::Panel2, &theme))
                    // The fill carries the ink; a key's words stay muted.
                    .tone(Tone::Muted, &theme)
            })
            .refine_style(&self.style)
            .child(text.clone());
        static_text(ElementId::Name(format!("kbd: {text}").into()), text, shown)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;
    use gpui::px;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let key = |text: &'static str| Kbd::new(Keystroke::parse(text).expect("a keystroke"));
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .p(px(8.))
                .bg(cx.theme().panel())
                .child(key("cmd-shift-p"))
                .child(key("escape").outline())
                .child(Kbd::label("↑↓"))
                .child(key("enter").appearance(false))
        }
    }

    crate::test::states!(
        |_, cx: &mut Context<Probe>| {
            crate::test::system(cx, OperatingSystem::Mac);
            Probe
        },
        (220., 40.),
        ["kbd: ⇧⌘P", "kbd: ⎋", "kbd: ↑↓", "kbd: ⏎"]
    );
}
