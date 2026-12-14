//! A line of words set one of saseon's ways: plain, as a wordmark, or as a micro line with space between its letters.

use gpui::{
    App, Div, FontWeight, InteractiveElement, Interactivity, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, px,
};

use crate::text::spaced_line;
use crate::theme::{DISPLAY, MONO};

/// The size of `.micro` in the draft (`design/src/routes/layout.css` in bunny-holes/burrow).
const MICRO_SIZE: f32 = 11.5;

/// The draft's `.micro` letter spacing, in em.
const MICRO_SPACING: f32 = 0.14;

/// The draft's `.micro` line height, in em.
const MICRO_LINE_HEIGHT: f32 = 1.2;

/// A line of words, drawn as it is given, in the text style around it unless it is styled. Like a div, it takes any
/// style and an id; unlike GPUI's `Text`, it puts nothing in the accessibility tree: wrap it in
/// [`static_text`](crate::a11y::static_text) for that. With [`Self::letter_spacing`] it is drawn with the same space
/// after every letter, which GPUI text has not.
#[derive(IntoElement)]
pub struct Label {
    base: Div,
    text: SharedString,
    spacing: Option<f32>,
}

impl Label {
    /// A line that says `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            base: div(),
            text: text.into(),
            spacing: None,
        }
    }

    /// A compact wordmark in the display face. The strip around it supplies its colour.
    pub fn title(text: impl Into<SharedString>) -> Self {
        let mut label = Self::new(text);
        label.base = label
            .base
            .font_family(DISPLAY)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(18.))
            .line_height(px(24.));
        label
    }

    /// A small line in the mono font, spaced and tall as the draft's `.micro`, drawn as it is given. The draft
    /// upper-cases `.micro` with CSS, which maps case by the page's language; GPUI maps case with no language, so the
    /// caller and its translations give the case the line is shown in (`PORT`). The colour is left to the caller,
    /// since it depends on what the line sits on.
    pub fn micro(text: impl Into<SharedString>) -> Self {
        let mut label = Self::new(text).letter_spacing(MICRO_SPACING);
        label.base = label
            .base
            .font_family(MONO)
            .text_size(px(MICRO_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .line_height(px(MICRO_SIZE * MICRO_LINE_HEIGHT));
        label
    }

    /// Put `em` after every letter, as CSS `letter-spacing` does. For a monospace font this matches the draft exactly.
    #[must_use]
    pub fn letter_spacing(mut self, em: f32) -> Self {
        self.spacing = Some(em);
        self
    }
}

impl Styled for Label {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for Label {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl RenderOnce for Label {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        match self.spacing {
            Some(em) => self.base.child(spaced_line(self.text, em)),
            None => self.base.child(self.text),
        }
    }
}
