//! Speech input, as GPUI Kit's `speech`: a [`SpeechState`] captures audio from an [`AudioInput`], feeds it to a
//! [`SpeechRecognizer`] and reports the text as [`SpeechEvent`]s; [`SpeechButton`] starts and stops it,
//! [`SpeechIndicator`] moves with the voice inside a stop button, and [`SpeechWaveform`] draws the input's levels as
//! bars or a water surface. The state and its traits are Kit's, taken into `saseon-kit`.
//!
//! saseon has no microphone or system recognizer of its own yet, as GPUI Kit without its `speech` feature: an app
//! gives the state its [`SpeechState::recognizer`] and its [`SpeechState::input`]. A state without them is not
//! available, and its button draws nothing unless [`SpeechButton::show_when_unsupported`].
//!
//! Drawn in the line language: the button a ghost one with a microphone, filled with the accent while it listens; the
//! waveform in the accent while the input is captured and in the muted ink at rest.

use gpui::{
    App, ElementId, Entity, Hsla, IntoElement, ParentElement as _, RenderOnce, StyleRefinement,
    Styled, Window, div, prelude::FluentBuilder as _, svg,
};
use gpui_base::StyledExt as _;

use crate::button::{Button, ButtonVariants as _};
use crate::component::Size;
use crate::icon::IconName;
use crate::theme::ActiveTheme as _;
use crate::theme::sized;
use crate::{Disableable, Sizable};

pub use saseon_kit::speech::{
    AudioFormat, AudioInput, AudioSink, RecognitionSession, SpeechError, SpeechEvent,
    SpeechRecognizer, SpeechSink, SpeechState, SpeechStatus,
};

/// The side of the glyph at `size`.
fn glyph_side(size: Size) -> f32 {
    match size {
        Size::XSmall => 12.,
        Size::Small => 14.,
        Size::Large => 20.,
        Size::Medium => 16.,
        Size::Size(length) => length.as_f32(),
    }
}

/// The stop glyph in `color`, at `size`.
fn stop_glyph(size: Size, color: Hsla) -> gpui::Svg {
    svg()
        .path(IconName::Square.path())
        .size(sized(size, glyph_side(size)))
        .text_color(color)
}

/// What a stop button shows while a [`SpeechState`] captures, GPUI Kit's `SpeechIndicator`: four bars that rise and
/// fall with the voice in the ink, breathing as dots in silence and still with reduced motion, turning into a stop
/// square under the pointer.
#[derive(IntoElement)]
pub struct SpeechIndicator {
    state: Entity<SpeechState>,
    size: Size,
    in_button: bool,
}

impl SpeechIndicator {
    /// An indicator for `state`.
    pub fn new(state: &Entity<SpeechState>) -> Self {
        Self {
            state: state.clone(),
            size: Size::default(),
            in_button: false,
        }
    }

    /// In a button that is filled: the bars take the colour of its words, and the stop square the one those have under
    /// the pointer, which is when it shows.
    fn in_button(mut self) -> Self {
        self.in_button = true;
        self
    }
}

impl Sizable for SpeechIndicator {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for SpeechIndicator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let ink = theme.ink();
        let stop = if self.in_button { theme.onplate() } else { ink };
        div()
            .size_full()
            .when(!self.in_button, |indicator| indicator.text_color(ink))
            .child(
                saseon_kit::speech::SpeechIndicator::new(&self.state)
                    .with_size(self.size)
                    .stop(move |size| stop_glyph(size, stop)),
            )
    }
}

/// A live waveform of a [`SpeechState`]'s input levels, GPUI Kit's `SpeechWaveform`: a bar for each level that grows
/// up and down from the midline, a dot in silence, scrolling toward the leading edge while it captures, or with
/// [`Self::liquid`] a water surface the voice sets in motion. It is in the accent while the input is captured and in the
/// muted ink at rest, 96px wide unless sized, as high as its [`Sizable`] size (12 to 24px).
#[derive(IntoElement)]
pub struct SpeechWaveform {
    inner: saseon_kit::speech::SpeechWaveform,
}

impl SpeechWaveform {
    /// A waveform for `state`.
    pub fn new(state: &Entity<SpeechState>) -> Self {
        Self {
            inner: saseon_kit::speech::SpeechWaveform::new(state),
        }
    }

    /// Draws the input as a water surface rather than bars: for a waveform that spans a row.
    #[must_use]
    pub fn liquid(mut self) -> Self {
        self.inner = self.inner.liquid();
        self
    }
}

impl Sizable for SpeechWaveform {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.inner = self.inner.with_size(size);
        self
    }
}

impl Styled for SpeechWaveform {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl RenderOnce for SpeechWaveform {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        self.inner.colors(theme.ring(), theme.muted())
    }
}

/// The button that starts and stops a [`SpeechState`]'s session, GPUI Kit's `SpeechButton`: a ghost button with a
/// microphone at rest and, while it captures, one filled with the accent, as all that is on, with a
/// [`SpeechIndicator`] (the stop square while the keyboard has it). A press starts or stops the session; while the last words are on their way it shows a loader and a press
/// does nothing. It is named "Start dictation", "Stop dictation" or "Dictation unavailable", and its tooltip says the
/// same. It draws nothing when the state has no recognizer, unless [`Self::show_when_unsupported`], and is disabled
/// while the recognizer says it cannot start.
#[derive(IntoElement)]
pub struct SpeechButton {
    id: ElementId,
    state: Entity<SpeechState>,
    size: Size,
    disabled: bool,
    show_when_unsupported: bool,
    style: StyleRefinement,
}

impl SpeechButton {
    /// A button for `state`.
    pub fn new(state: &Entity<SpeechState>) -> Self {
        Self {
            id: ("speech-button", state.entity_id()).into(),
            state: state.clone(),
            size: Size::default(),
            disabled: false,
            show_when_unsupported: false,
            style: StyleRefinement::default(),
        }
    }

    /// Draws it disabled, in place of nothing, when the state has no recognizer.
    #[must_use]
    pub fn show_when_unsupported(mut self, show: bool) -> Self {
        self.show_when_unsupported = show;
        self
    }
}

impl Sizable for SpeechButton {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for SpeechButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Disableable for SpeechButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for SpeechButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Kept here rather than in the button so that the keyboard's focus can show the stop square.
        let focus = window
            .use_keyed_state(
                ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), "focus".into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let keyboard = focus.is_focused(window) && window.last_input_was_keyboard();
        let state = self.state.read(cx);
        let status = state.status();
        if !state.has_recognizer() && !self.show_when_unsupported {
            return div().into_any_element();
        }
        // A running session can still be stopped when the recognizer turns unavailable.
        let available = status.is_active() || state.is_available(cx);
        let capturing = status.is_capturing();
        let stopping = status == SpeechStatus::Stopping;
        let label = if !available {
            "Dictation unavailable"
        } else if capturing {
            "Stop dictation"
        } else {
            "Start dictation"
        };
        let icon = if stopping {
            IconName::Loader
        } else if capturing {
            IconName::Square
        } else {
            IconName::Mic
        };
        let button = if capturing && !keyboard {
            let side = glyph_side(self.size) + 4.;
            Button::new(self.id).label(label).child(
                div().size(sized(self.size, side)).child(
                    SpeechIndicator::new(&self.state)
                        .with_size(self.size)
                        .in_button(),
                ),
            )
        } else {
            Button::icon_only(self.id, icon, label)
        };
        div()
            .flex_none()
            .refine_style(&self.style)
            .child(
                if capturing {
                    button.primary()
                } else {
                    button.ghost()
                }
                .with_size(self.size)
                .track_focus(&focus)
                .disabled(self.disabled || !available)
                .tooltip(label)
                .on_click({
                    let state = self.state.clone();
                    move |_, _, cx| {
                        state.update(cx, |state, cx| {
                            if state.status() != SpeechStatus::Stopping {
                                state.toggle(cx);
                            }
                        });
                    }
                }),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests;
