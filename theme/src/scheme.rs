//! [Skeleton](https://www.skeleton.dev)'s colour system as it is: a [`Scheme`] is Skeleton's theme, for each of seven
//! [`Role`]s a [`Palette`] of eleven OKLCH [`Shade`]s and the colour text takes on each.

use crate::color::Oklch;
use crate::palettes::{
    AMBER, APRICOT, BLUE, BRIGHT_AMBER, COOL_GREY, CORAL, EMERALD, GREEN, ICE, INK_PAPER, JADE,
    LEAF, MINT, PAPER, RED, ROSE, SAND, TANGERINE, YELLOW,
};

/// What a palette is for: Skeleton's seven roles.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Role {
    /// The signal: what is on, new or this one.
    Primary,
    /// A second signal. A scheme with one signal gives this role its surface greys.
    Secondary,
    /// A third signal, given the surface greys the same way.
    Tertiary,
    /// What went well.
    Success,
    /// What asks for a look.
    Warning,
    /// What failed.
    Error,
    /// Grounds, panels, text and lines.
    Surface,
}

impl Role {
    /// Every role, in Skeleton's order.
    pub const ALL: [Self; 7] = [
        Self::Primary,
        Self::Secondary,
        Self::Tertiary,
        Self::Success,
        Self::Warning,
        Self::Error,
        Self::Surface,
    ];

    /// The name Skeleton's stylesheets give the role: `primary` in `--color-primary-500`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Tertiary => "tertiary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Surface => "surface",
        }
    }
}

/// One step of a palette, Skeleton's shade: from the lightest, 50, to the darkest, 950.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Shade {
    /// Shade 50, the lightest.
    S50,
    /// Shade 100.
    S100,
    /// Shade 200.
    S200,
    /// Shade 300.
    S300,
    /// Shade 400.
    S400,
    /// Shade 500.
    S500,
    /// Shade 600.
    S600,
    /// Shade 700.
    S700,
    /// Shade 800.
    S800,
    /// Shade 900.
    S900,
    /// Shade 950, the darkest.
    S950,
}

impl Shade {
    /// Every shade, from the lightest.
    pub const ALL: [Self; 11] = [
        Self::S50,
        Self::S100,
        Self::S200,
        Self::S300,
        Self::S400,
        Self::S500,
        Self::S600,
        Self::S700,
        Self::S800,
        Self::S900,
        Self::S950,
    ];

    /// The number Skeleton's stylesheets give the shade: `500` in `--color-primary-500`.
    pub const fn number(self) -> u16 {
        match self {
            Self::S50 => 50,
            Self::S100 => 100,
            Self::S200 => 200,
            Self::S300 => 300,
            Self::S400 => 400,
            Self::S500 => 500,
            Self::S600 => 600,
            Self::S700 => 700,
            Self::S800 => 800,
            Self::S900 => 900,
            Self::S950 => 950,
        }
    }
}

/// One role's colours, Skeleton's palette: eleven shades, and the colour text takes on them, `contrast_dark` on the
/// lighter shades and `contrast_light` from `light_from` on. Skeleton's theme generator writes the same: each shade,
/// then `--color-{role}-contrast-dark`, `-contrast-light` and which of the two each shade takes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Palette {
    shades: [Oklch; 11],
    contrast_dark: Oklch,
    contrast_light: Oklch,
    light_from: Shade,
}

impl Palette {
    /// A palette of `shades` from 50 to 950, with `contrast_dark` the colour of text on the shades lighter than
    /// `light_from` and `contrast_light` on `light_from` and darker. It is `const`, so a palette can be a `const` or a
    /// `static`, and a [`Scheme`] of it too.
    pub const fn new(
        shades: [Oklch; 11],
        contrast_dark: Oklch,
        contrast_light: Oklch,
        light_from: Shade,
    ) -> Self {
        Self {
            shades,
            contrast_dark,
            contrast_light,
            light_from,
        }
    }

    /// The colour at `shade`: Skeleton's `--color-{role}-{shade}`.
    pub const fn shade(&self, shade: Shade) -> Oklch {
        self.shades[shade as usize]
    }

    /// The colour of text on `shade`: Skeleton's `--color-{role}-contrast-{shade}`.
    pub const fn contrast(&self, shade: Shade) -> Oklch {
        if shade as usize >= self.light_from as usize {
            self.contrast_light
        } else {
            self.contrast_dark
        }
    }

    /// The dark colour of text, on the lighter shades.
    pub const fn contrast_dark(&self) -> Oklch {
        self.contrast_dark
    }

    /// The light colour of text, from [`Self::light_from`] on.
    pub const fn contrast_light(&self) -> Oklch {
        self.contrast_light
    }

    /// The first shade text is light on.
    pub const fn light_from(&self) -> Shade {
        self.light_from
    }
}

/// A colour scheme, Skeleton's theme: a [`Palette`] for each [`Role`]. On the web it is `web/themes/{name}.css`, taken
/// with `data-theme="{name}"`. The schemes saseon gives are few and named after lines; an app makes its own with
/// [`Scheme::new`]:
///
/// ```
/// use saseon_theme::{Palette, Scheme, Shade, oklch, palettes};
///
/// const TEAL: Palette = Palette::new(
///     [
///         oklch(0.98, 0.014, 180.),
///         oklch(0.95, 0.03, 180.),
///         oklch(0.91, 0.06, 180.),
///         oklch(0.85, 0.09, 180.),
///         oklch(0.78, 0.12, 180.),
///         oklch(0.7, 0.12, 182.),
///         oklch(0.6, 0.11, 184.),
///         oklch(0.51, 0.09, 186.),
///         oklch(0.43, 0.07, 188.),
///         oklch(0.38, 0.06, 190.),
///         oklch(0.27, 0.05, 192.),
///     ],
///     oklch(0.18, 0.004, 264.),
///     oklch(0.98, 0.014, 180.),
///     Shade::S600,
/// );
///
/// static MINE: Scheme = Scheme::new("mine", TEAL, palettes::COOL_GREY).success(palettes::EMERALD);
/// ```
///
/// A scheme read while the app runs, from a file for one, is made once and leaked, `Box::leak(Box::new(scheme))`, since
/// a theme holds its scheme as `&'static`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Scheme {
    name: &'static str,
    primary: Palette,
    secondary: Palette,
    tertiary: Palette,
    success: Palette,
    warning: Palette,
    error: Palette,
    surface: Palette,
    pub(crate) overrides: [Option<[Oklch; 2]>; crate::Token::ALL.len()],
}

impl Scheme {
    /// saseon (사선, 斜線, "diagonal line"): one apricot signal on white panels and warm paper, the line language's own
    /// colours. Its second and third signals are its surface greys.
    pub const SASEON: Self = Self::new("saseon", APRICOT, PAPER);

    /// jikseon (직선, 直線, "straight line"): saseon with a clear orange for its signal.
    pub const JIKSEON: Self = Self::new("jikseon", TANGERINE, PAPER);

    /// gokseon (곡선, 曲線, "curved line"): saseon with coral for its signal.
    pub const GOKSEON: Self = Self::new("gokseon", CORAL, PAPER);

    /// neungseon (능선, 稜線, "ridge line"): saseon with a fresh green for its signal.
    pub const NEUNGSEON: Self = Self::new("neungseon", JADE, PAPER);

    /// silseon (실선, 實線, "solid line"): one blue signal on cool greys, plain and quiet. Its second and third signals
    /// are its surface greys.
    pub const SILSEON: Self = Self::new("silseon", BLUE, COOL_GREY)
        .success(EMERALD)
        .warning(AMBER);

    /// gwangseon (광선, 光線, "ray of light"): an amber signal on ink black and paper, made for the dark look first: the
    /// signals and the statuses sit light on the ink at 400.
    pub const GWANGSEON: Self = Self::new("gwangseon", BRIGHT_AMBER, INK_PAPER)
        .secondary(ICE)
        .tertiary(MINT)
        .success(LEAF)
        .warning(SAND)
        .error(ROSE);

    /// Every scheme saseon gives, the default first.
    pub const ALL: [&'static Self; 6] = [
        &Self::SASEON,
        &Self::JIKSEON,
        &Self::GOKSEON,
        &Self::NEUNGSEON,
        &Self::SILSEON,
        &Self::GWANGSEON,
    ];

    /// A scheme named `name` with `primary` as its signal and `surface` as its greys. Its second and third signals are
    /// the surface greys, as a scheme with one signal has them, and its statuses saseon's own green, yellow and red
    /// ([`palettes::GREEN`](crate::palettes::GREEN), [`YELLOW`](crate::palettes::YELLOW),
    /// [`RED`](crate::palettes::RED)); the builders after it give any of them a palette of its own.
    pub const fn new(name: &'static str, primary: Palette, surface: Palette) -> Self {
        Self {
            name,
            primary,
            secondary: surface,
            tertiary: surface,
            success: GREEN,
            warning: YELLOW,
            error: RED,
            surface,
            overrides: [None; crate::Token::ALL.len()],
        }
    }

    /// The second signal.
    #[must_use]
    pub const fn secondary(mut self, palette: Palette) -> Self {
        self.secondary = palette;
        self
    }

    /// The third signal.
    #[must_use]
    pub const fn tertiary(mut self, palette: Palette) -> Self {
        self.tertiary = palette;
        self
    }

    /// What went well.
    #[must_use]
    pub const fn success(mut self, palette: Palette) -> Self {
        self.success = palette;
        self
    }

    /// What asks for a look.
    #[must_use]
    pub const fn warning(mut self, palette: Palette) -> Self {
        self.warning = palette;
        self
    }

    /// What failed.
    #[must_use]
    pub const fn error(mut self, palette: Palette) -> Self {
        self.error = palette;
        self
    }

    /// The scheme's name: its file and its `data-theme` on the web.
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The palette of `role`.
    pub const fn palette(&self, role: Role) -> &Palette {
        match role {
            Role::Primary => &self.primary,
            Role::Secondary => &self.secondary,
            Role::Tertiary => &self.tertiary,
            Role::Success => &self.success,
            Role::Warning => &self.warning,
            Role::Error => &self.error,
            Role::Surface => &self.surface,
        }
    }

    /// A role's colour at a shade, in GPUI's colour: Skeleton's `--color-{role}-{shade}`.
    #[cfg(feature = "gpui")]
    pub fn color(&self, role: Role, shade: Shade) -> gpui::Hsla {
        self.palette(role).shade(shade).to_hsla()
    }

    /// The colour of text on a role's shade, in GPUI's colour: Skeleton's `--color-{role}-contrast-{shade}`.
    #[cfg(feature = "gpui")]
    pub fn contrast(&self, role: Role, shade: Shade) -> gpui::Hsla {
        self.palette(role).contrast(shade).to_hsla()
    }
}
