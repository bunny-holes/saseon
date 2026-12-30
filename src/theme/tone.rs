//! What a line or a box is, by name rather than by colour: a part takes its colour from the theme by what it says.

/// The colour of text or of a thin line, by what it says rather than by its value: a part takes it from the theme with
/// `Theme::tone`, so an app names what a line is and never writes a colour.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tone {
    /// `ink`: text and lines that matter.
    Ink,
    /// `muted`: details, and the text that matters less.
    Muted,
    /// `hair`: a line that divides or edges a box. Not for text.
    Hair,
    /// `faint`: the quieter line of a box that only says something. Not for text.
    Faint,
    /// A line or a mark that calls the eye on the panel: the accent in the shade of `ring`, which stands 3:1 off the panel,
    /// as the accent itself, a fill, may not. Not for text; `Signal` is the accent for text.
    Accent,
    /// `signal`: the accent as text, or as a line on `panel2`.
    Signal,
    /// `success`: what went well.
    Success,
    /// `warning`: what asks for a look.
    Warning,
    /// `error`: what failed.
    Error,
    /// `onplate`: text on the plate.
    OnPlate,
    /// `onaccent`: text on the accent.
    OnAccent,
    /// The veil's white: text on the veil.
    OnVeil,
}

/// What a box is filled with. Each fill carries the colour of what is written on it, so a box and its text never
/// disagree: `Theme::fill` gives both.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fill {
    /// `ground`, with `ink`: what lies under the window's panels.
    Ground,
    /// `panel`, with `ink`: a window and its boxes.
    Panel,
    /// `panel2`, with `ink`: a step off the panel.
    Panel2,
    /// `plate`, with `onplate`: a filled notice or command.
    Plate,
    /// `accent`, with `onaccent`: the one thing that calls the eye.
    Accent,
    /// `success`, with `onsuccess`.
    Success,
    /// `warning`, with `onwarning`.
    Warning,
    /// `error`, with `onerror`.
    Error,
    /// `selection`, with `ink`: what is chosen in a text field.
    Selection,
    /// The veil, black at 60%, with white: what covers a picture, and the scrim under a dialog.
    Veil,
}

/// A colour resolved when the control draws. Use a [`Tone`] to follow the
/// current theme or supply a colour from an external palette.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Color {
    /// A named colour in the current theme.
    Tone(Tone),
    /// An application-supplied colour.
    Value(gpui::Hsla),
}

impl From<Tone> for Color {
    fn from(tone: Tone) -> Self {
        Self::Tone(tone)
    }
}

impl From<gpui::Hsla> for Color {
    fn from(color: gpui::Hsla) -> Self {
        Self::Value(color)
    }
}

impl Color {
    /// Reads the token from `theme` or returns the value supplied by the app.
    pub fn resolve(self, theme: &super::Theme) -> gpui::Hsla {
        match self {
            Self::Tone(tone) => theme.tone(tone),
            Self::Value(value) => value,
        }
    }
}
