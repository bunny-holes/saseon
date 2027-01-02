//! A line of words set one of saseon's ways: plain, as a wordmark, or as a micro line with space between its letters;
//! with GPUI Kit's builders, a quieter second part ([`Label::secondary`]), its text hidden ([`Label::masked`]) or the
//! words a search found marked in `signal`, the colour of a link ([`Label::highlights`], a [`HighlightsMatch`]).

use gpui::{
    App, Div, ElementId, FontWeight, HighlightStyle, InteractiveElement, Interactivity,
    IntoElement, ParentElement as _, RenderOnce, SharedString, StyleRefinement, Styled, StyledText,
    Window, div,
};

use crate::styled::ThemeStyled as _;
use crate::text::{Step, spaced_line};
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, mono};
use gpui::{StatefulInteractiveElement as _, prelude::FluentBuilder as _};
use gpui_base::{TestSupportExt as _, TestTextExt as _};

pub use saseon_kit::label::HighlightsMatch;

/// What a masked label shows for each of its characters.
const MASK: &str = "•";

/// The size of `.micro` in the draft (`design/src/routes/layout.css` in bunny-holes/burrow).
const MICRO_SIZE: f32 = 11.5;

/// The draft's `.micro` letter spacing, in em.
const MICRO_SPACING: f32 = 0.14;

/// The draft's `.micro` line height, in em.
const MICRO_LINE_HEIGHT: f32 = 1.2;

/// A line of words, drawn as it is given, in the text style around it unless it is styled. Like a div, it takes any
/// style and an id. When its parent does not already announce the words, use
/// [`Self::accessible`] or [`static_text`](crate::a11y::static_text). With [`Self::letter_spacing`] it is drawn with the same space
/// after every letter, which GPUI text has not.
#[derive(IntoElement)]
pub struct Label {
    base: Div,
    text: SharedString,
    spacing: Option<f32>,
    secondary: Option<SharedString>,
    masked: bool,
    selectable: bool,
    accessible: bool,
    highlights: Option<HighlightsMatch>,
}

impl Label {
    /// A line that says `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            base: div(),
            text: text.into(),
            spacing: None,
            secondary: None,
            masked: false,
            selectable: false,
            accessible: false,
            highlights: None,
        }
    }

    /// Give the line an id, as GPUI Kit's `Label::id`: for labels drawn side by side from one call, such as in a loop.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.base.interactivity().element_id = Some(id.into());
        self
    }

    /// Expose the displayed words as a native label, except for masked content.
    /// Give repeated labels in the same parent distinct [`Self::id`]s.
    #[must_use]
    #[track_caller]
    pub fn accessible(mut self) -> Self {
        self.accessible = true;
        self.base
            .interactivity()
            .element_id
            .get_or_insert(ElementId::from(std::panic::Location::caller()));
        self
    }

    /// Lets the user select and copy this text, including across adjacent labels.
    /// Masked content stays private. Give repeating rows distinct [`Self::id`]s.
    #[must_use]
    #[track_caller]
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        if selectable {
            self.base
                .interactivity()
                .element_id
                .get_or_insert(ElementId::from(std::panic::Location::caller()));
        }
        self
    }

    /// Follow the words with `secondary`, after a space, in the muted ink.
    #[must_use]
    pub fn secondary(mut self, secondary: impl Into<SharedString>) -> Self {
        self.secondary = Some(secondary.into());
        self
    }

    /// Show a dot for each character in place of the words, as a password is shown.
    #[must_use]
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Mark in `signal`, the colour of a link, the words `text` matches: every place they are, or with [`HighlightsMatch::Prefix`] only the
    /// start, without regard to case.
    #[must_use]
    pub fn highlights(mut self, text: impl Into<HighlightsMatch>) -> Self {
        self.highlights = Some(text.into());
        self
    }

    /// A compact wordmark in the display face. The strip around it supplies its colour.
    pub fn title(text: impl Into<SharedString>) -> Self {
        let mut label = Self::new(text);
        label.base = label.base.step(Step::Name);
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
            .font_family(mono())
            .text_size(unit(MICRO_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .line_height(unit(MICRO_SIZE * MICRO_LINE_HEIGHT));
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
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut text: SharedString = match &self.secondary {
            Some(secondary) => format!("{} {secondary}", self.text).into(),
            None => self.text.clone(),
        };
        if self.masked {
            text = MASK.repeat(text.chars().count()).into();
        }
        // Only a label with marks reads the theme, so a plain one draws with none set.
        let mut highlights = Vec::new();
        if !self.masked && self.secondary.is_some() {
            highlights.push((
                self.text.len()..text.len(),
                HighlightStyle {
                    color: Some(cx.theme().muted()),
                    ..HighlightStyle::default()
                },
            ));
        }
        if !self.masked
            && let Some(matched) = &self.highlights
        {
            let accent = HighlightStyle {
                color: Some(cx.theme().signal()),
                ..HighlightStyle::default()
            };
            highlights.extend(
                matched
                    .ranges(&text)
                    .into_iter()
                    .map(|range| (range, accent)),
            );
        }
        let shown = !self.masked && !text.is_empty();
        let value = self.accessible.then(|| text.clone());
        let id = self.accessible.then(|| {
            self.base
                .interactivity()
                .element_id
                .take()
                .expect("accessible labels have an id")
        });
        let line = if self.selectable && shown {
            let span = gpui_base::SelectableText::new("selection", text).in_paint_order();
            self.base.child(if highlights.is_empty() {
                span
            } else {
                span.highlights(gpui::combine_highlights(Vec::new(), highlights))
            })
        } else {
            match self.spacing {
                Some(em) => self.base.child(spaced_line(text, em)),
                None if highlights.is_empty() => self.base.child(text),
                None => self.base.child(
                    StyledText::new(text)
                        .with_highlights(gpui::combine_highlights(Vec::new(), highlights)),
                ),
            }
        };
        if let (Some(id), Some(value)) = (id, value) {
            line.id(id)
                .when(shown, |label| {
                    label.role(gpui::Role::Label).aria_value(value.clone())
                })
                .test_support()
                .test_text(value)
                .into_any_element()
        } else {
            line.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;
    use gpui::px;

    /// A label of each of GPUI Kit's kinds: with a second part, with a search's matches, with a prefix, and masked.
    struct Probe;

    impl Probe {
        fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
            Self
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = cx.theme();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(16.))
                .bg(theme.panel())
                .text_color(theme.ink())
                .child(
                    Label::new("Rust")
                        .secondary("2015")
                        .debug_selector(|| "secondary".into()),
                )
                .child(
                    Label::new("Banana bread")
                        .highlights("an")
                        .debug_selector(|| "highlights".into()),
                )
                .child(
                    Label::new("Banana bread")
                        .highlights(HighlightsMatch::Prefix("ban".into()))
                        .debug_selector(|| "prefix".into()),
                )
                .child(
                    Label::new("secret")
                        .masked(true)
                        .debug_selector(|| "masked".into()),
                )
        }
    }

    /// The second part and the matches on the panel, where text is set (GPUI Kit's `background`), in every scheme and
    /// look.
    #[test]
    fn the_marks_read_on_the_panel() {
        use crate::test::{self, Need, Pair};
        use crate::theme::{Scheme, Theme, ThemeMode};

        for scheme in Scheme::ALL {
            for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
                let theme = Theme::new(scheme, look);
                let pairs = [
                    Pair::new(
                        "muted on panel: a second part",
                        theme.muted(),
                        theme.panel(),
                        Need::Text,
                    ),
                    Pair::new(
                        "signal on panel: a match",
                        theme.signal(),
                        theme.panel(),
                        Need::Text,
                    ),
                ];
                insta::assert_snapshot!(
                    format!("label_contrast_{}_{name}", scheme.name()),
                    test::contrast_table(&pairs)
                );
                let under: Vec<&str> = pairs
                    .iter()
                    .filter(|pair| !pair.passes())
                    .map(Pair::what)
                    .collect();
                assert!(under.is_empty(), "{} {name}: {under:?}", scheme.name());
            }
        }
    }

    crate::test::states!(
        Probe::new,
        (240., 160.),
        ["secondary", "highlights", "prefix", "masked"]
    );
}
