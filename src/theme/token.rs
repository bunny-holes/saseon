//! The tokens every part draws with, and the shades each takes out of a scheme in light and in dark: the pairing
//! `web/line.css` writes as `light-dark()`, so light and dark are two looks of one scheme, not two schemes.

use crate::theme::color::Oklch;
use crate::theme::scheme::{Role, Scheme, Shade};

/// Light or dark, the look of a theme: which shade of each pair a token takes. GPUI Kit's name for it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ThemeMode {
    /// Dark ink on light panels.
    Light,
    /// Light ink on dark panels.
    Dark,
}

impl ThemeMode {
    /// Both looks, light first.
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    /// Whether it is the dark look.
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    /// `light` or `dark`, as a stylesheet's `color-scheme` names it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

impl From<gpui::WindowAppearance> for ThemeMode {
    fn from(appearance: gpui::WindowAppearance) -> Self {
        match appearance {
            gpui::WindowAppearance::Light | gpui::WindowAppearance::VibrantLight => Self::Light,
            gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark => Self::Dark,
        }
    }
}

/// A colour every part draws with, named by what it does. Each is a role's shade, or the colour of text on it, one
/// shade in light and another in dark ([`Token::pairing`]). `web/line.css` declares the same, by the same names.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Token {
    /// What lies under the window: the page around it.
    Ground,
    /// The surface of a window and its boxes.
    Panel,
    /// A step off the panel: what a control on the panel fills with under the pointer.
    Panel2,
    /// Text and lines that matter: the strongest colour on the panel.
    Ink,
    /// Icons and the text that matters less.
    Muted,
    /// A thin line that divides or edges a box, and a control's line while it is off: surface 500 in both looks, so it
    /// stands 3:1 off the panel in every scheme.
    Hair,
    /// The line of a box that only says something, quieter than `Hair`.
    Faint,
    /// The one colour that calls the eye: what is on, new or this one. What is chosen of several is `Plate`.
    Accent,
    /// What is chosen, and the filled surface of a notice: the ink colour, so it stands out from the panel.
    Plate,
    /// Text and lines on the plate.
    OnPlate,
    /// Text and lines on the accent.
    OnAccent,
    /// The accent dark enough in light, and light enough in dark, to be read as text on the panel and to stand 3:1 as a
    /// line on `Panel2`: a link, what is under way.
    Signal,
    /// The focus ring: the accent, a step darker in light, so it stands 3:1 on `Panel2` as well as on the panel.
    Ring,
    /// What went well, as text or a line on the panel, and the fill of a notice that says so.
    Success,
    /// Text and lines on `Success`.
    OnSuccess,
    /// What asks for a look, as text or a line on the panel, and the fill of a notice that says so.
    Warning,
    /// Text and lines on `Warning`.
    OnWarning,
    /// What failed, as text or a line on the panel, and the fill of a notice that says so.
    Error,
    /// Text and lines on `Error`.
    OnError,
    /// What is chosen in a text field, behind the ink.
    Selection,
}

/// Where a [`Token`] comes from: a role, whether it is the colour of text on that role, and its shade in each look.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pairing {
    /// The role the colour is taken from.
    pub role: Role,
    /// Whether it is the colour of text on the role's shade rather than the shade itself.
    pub contrast: bool,
    /// The shade in light.
    pub light: Shade,
    /// The shade in dark.
    pub dark: Shade,
}

impl Pairing {
    const fn of(role: Role, light: Shade, dark: Shade) -> Self {
        Self {
            role,
            contrast: false,
            light,
            dark,
        }
    }

    const fn on(role: Role, light: Shade, dark: Shade) -> Self {
        Self {
            role,
            contrast: true,
            light,
            dark,
        }
    }

    /// The shade the pairing takes in `mode`.
    pub const fn shade(self, mode: ThemeMode) -> Shade {
        match mode {
            ThemeMode::Light => self.light,
            ThemeMode::Dark => self.dark,
        }
    }
}

impl Token {
    /// Every token, in the order a theme lists them.
    pub const ALL: [Self; 20] = [
        Self::Ground,
        Self::Panel,
        Self::Panel2,
        Self::Ink,
        Self::Muted,
        Self::Hair,
        Self::Faint,
        Self::Accent,
        Self::Plate,
        Self::OnPlate,
        Self::OnAccent,
        Self::Signal,
        Self::Ring,
        Self::Success,
        Self::OnSuccess,
        Self::Warning,
        Self::OnWarning,
        Self::Error,
        Self::OnError,
        Self::Selection,
    ];

    /// The token's name, as `web/line.css` declares it (`--panel2`) and a theme's accessor reads it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ground => "ground",
            Self::Panel => "panel",
            Self::Panel2 => "panel2",
            Self::Ink => "ink",
            Self::Muted => "muted",
            Self::Hair => "hair",
            Self::Faint => "faint",
            Self::Accent => "accent",
            Self::Plate => "plate",
            Self::OnPlate => "onplate",
            Self::OnAccent => "onaccent",
            Self::Signal => "signal",
            Self::Ring => "ring",
            Self::Success => "success",
            Self::OnSuccess => "onsuccess",
            Self::Warning => "warning",
            Self::OnWarning => "onwarning",
            Self::Error => "error",
            Self::OnError => "onerror",
            Self::Selection => "selection",
        }
    }

    /// Where the token comes from in light and in dark, as `web/line.css` pairs it.
    pub const fn pairing(self) -> Pairing {
        use Role::{Error, Primary, Success, Surface, Warning};
        use Shade::{S50, S100, S200, S300, S400, S500, S600, S700, S800, S900, S950};
        match self {
            Self::Ground => Pairing::of(Surface, S200, S950),
            Self::Panel => Pairing::of(Surface, S50, S900),
            Self::Panel2 => Pairing::of(Surface, S100, S800),
            Self::Ink => Pairing::of(Surface, S950, S50),
            Self::Plate => Pairing::of(Surface, S200, S700),
            Self::Muted => Pairing::of(Surface, S600, S400),
            Self::Hair => Pairing::of(Surface, S300, S700),
            Self::Faint => Pairing::of(Surface, S300, S800),
            Self::Accent => Pairing::of(Primary, S500, S400),
            Self::OnPlate => Pairing::of(Surface, S950, S50),
            Self::OnAccent => Pairing::on(Primary, S500, S400),
            Self::Signal => Pairing::of(Primary, S700, S400),
            Self::Ring => Pairing::of(Primary, S600, S400),
            Self::Success => Pairing::of(Success, S800, S400),
            Self::OnSuccess => Pairing::on(Success, S800, S400),
            Self::Warning => Pairing::of(Warning, S800, S400),
            Self::OnWarning => Pairing::on(Warning, S800, S400),
            Self::Error => Pairing::of(Error, S700, S400),
            Self::OnError => Pairing::on(Error, S700, S400),
            Self::Selection => Pairing::of(Primary, S200, S800),
        }
    }
}

impl Scheme {
    /// Give a semantic token its light and dark values. The underlying palettes
    /// stay available for the roles the app has not changed.
    #[must_use]
    pub const fn with_token(mut self, token: Token, light: Oklch, dark: Oklch) -> Self {
        self.overrides[token as usize] = Some([light, dark]);
        self
    }

    /// The colour `token` takes in this scheme in `mode`.
    pub const fn token(&self, token: Token, mode: ThemeMode) -> Oklch {
        if let Some(values) = self.overrides[token as usize] {
            return values[mode as usize];
        }
        let pairing = token.pairing();
        let palette = self.palette(pairing.role);
        let shade = pairing.shade(mode);
        if pairing.contrast {
            palette.contrast(shade)
        } else {
            palette.shade(shade)
        }
    }
}
