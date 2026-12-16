//! The colours of saseon's line language, in [Skeleton](https://www.skeleton.dev)'s colour system as it is. A [`Scheme`]
//! is Skeleton's theme: for each of seven roles a palette of eleven OKLCH shades, and the colour text takes on each.
//! `web/themes/` writes the same numbers for the web, and a test here fails when the two differ. A [`Theme`] is what
//! the parts draw with: tokens paired out of one scheme for light or for dark, the way `web/line.css` pairs them, so
//! light and dark are two looks of one scheme, not two schemes. The only file that makes colours.
//!
//! After [`crate::init`] the behaviour layer under the parts (GPUI Kit's `gpui-base`) draws in the theme too: each time
//! a theme is set it takes its look and its colours, so what that layer draws itself is saseon's, never Kit's.

use gpui::{
    App, Bounds, Element, ElementId, Global, GlobalElementId, Hsla, InspectorElementId,
    IntoElement, LayoutId, Pixels, Rgba, Window, WindowAppearance,
};

/// Light or dark, the look of a theme: which shade of each pair a token takes. GPUI Kit's name for it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    /// Dark ink on light panels.
    Light,
    /// Light ink on dark panels.
    Dark,
}

impl ThemeMode {
    /// Whether it is the dark look.
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

impl From<WindowAppearance> for ThemeMode {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
        }
    }
}

/// What a palette is for: Skeleton's seven roles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    /// The signal: what is on, chosen or new.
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

/// One step of a palette, Skeleton's shade: from the lightest, 50, to the darkest, 950.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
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

/// A colour as the web writes it, `oklch(l c h)`: lightness from 0 to 1, chroma, and hue in degrees.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Oklch {
    l: f32,
    c: f32,
    h: f32,
}

const fn oklch(l: f32, c: f32, h: f32) -> Oklch {
    Oklch { l, c, h }
}

impl Oklch {
    /// The colour in sRGB, the way a browser draws it on an sRGB screen: through Oklab to linear light, each channel
    /// clipped to what sRGB holds.
    fn to_hsla(self) -> Hsla {
        let (sin, cos) = f64::from(self.h).to_radians().sin_cos();
        let lightness = f64::from(self.l);
        let (a, b) = (f64::from(self.c) * cos, f64::from(self.c) * sin);
        let long = (lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let middle = (lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let short = (lightness - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
        Rgba {
            r: encode(4.076_741_662_1 * long - 3.307_711_591_3 * middle + 0.230_969_929_2 * short),
            g: encode(-1.268_438_004_6 * long + 2.609_757_401_1 * middle - 0.341_319_396_5 * short),
            b: encode(-0.004_196_086_3 * long - 0.703_418_614_7 * middle + 1.707_614_701 * short),
            a: 1.,
        }
        .into()
    }
}

/// A channel of linear light on sRGB's transfer curve, clipped to 0..=1.
fn encode(linear: f64) -> f32 {
    let linear = linear.clamp(0., 1.);
    let encoded = if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1. / 2.4) - 0.055
    };
    encoded as f32
}

/// One role's colours, Skeleton's palette: eleven shades, and the colour text takes on them, `contrast_dark` on the
/// lighter shades and `contrast_light` from `light_from` on.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Palette {
    shades: [Oklch; 11],
    contrast_dark: Oklch,
    contrast_light: Oklch,
    light_from: Shade,
}

impl Palette {
    const fn shade(&self, shade: Shade) -> Oklch {
        self.shades[shade as usize]
    }

    fn contrast(&self, shade: Shade) -> Oklch {
        if shade >= self.light_from {
            self.contrast_light
        } else {
            self.contrast_dark
        }
    }
}

/// A colour scheme, Skeleton's theme: a palette for each [`Role`]. On the web it is `web/themes/{name}.css`, taken with
/// `data-theme="{name}"`. The schemes here are few and named after lines.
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
}

impl Scheme {
    /// saseon (사선, 斜線, "diagonal line"): one orange signal on warm greys, the line language's own colours and the
    /// default. Its second and third signals are its surface greys.
    pub const SASEON: Self = Self {
        name: "saseon",
        primary: ORANGE,
        secondary: WARM_GREY,
        tertiary: WARM_GREY,
        success: GREEN,
        warning: YELLOW,
        error: RED,
        surface: WARM_GREY,
    };

    /// silseon (실선, 實線, "solid line"): one blue signal on cool greys, plain and quiet. Its second and third signals
    /// are its surface greys.
    pub const SILSEON: Self = Self {
        name: "silseon",
        primary: BLUE,
        secondary: COOL_GREY,
        tertiary: COOL_GREY,
        success: EMERALD,
        warning: AMBER,
        error: RED,
        surface: COOL_GREY,
    };

    /// gwangseon (광선, 光線, "ray of light"): an amber signal on ink black and paper, made for the dark look first: the
    /// signals and the statuses sit light on the ink at 400.
    pub const GWANGSEON: Self = Self {
        name: "gwangseon",
        primary: BRIGHT_AMBER,
        secondary: ICE,
        tertiary: MINT,
        success: LEAF,
        warning: SAND,
        error: ROSE,
        surface: INK_PAPER,
    };

    /// Every scheme saseon gives, the default first.
    pub const ALL: [&'static Self; 3] = [&Self::SASEON, &Self::SILSEON, &Self::GWANGSEON];

    /// The scheme's name: its file and its `data-theme` on the web.
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// A role's colour at a shade: Skeleton's `--color-{role}-{shade}`.
    pub fn color(&self, role: Role, shade: Shade) -> Hsla {
        self.palette(role).shade(shade).to_hsla()
    }

    /// The colour of text on a role's shade: Skeleton's `--color-{role}-contrast-{shade}`.
    pub fn contrast(&self, role: Role, shade: Shade) -> Hsla {
        self.palette(role).contrast(shade).to_hsla()
    }

    const fn palette(&self, role: Role) -> &Palette {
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
}

/// saseon's signal: orange, light text from 600 on.
const ORANGE: Palette = Palette {
    shades: [
        oklch(0.97, 0.02, 50.),
        oklch(0.93, 0.05, 48.),
        oklch(0.87, 0.09, 46.),
        oklch(0.8, 0.13, 45.),
        oklch(0.73, 0.17, 44.),
        oklch(0.66, 0.19, 41.),
        oklch(0.6, 0.18, 39.),
        oklch(0.52, 0.16, 37.),
        oklch(0.44, 0.13, 36.),
        oklch(0.36, 0.1, 35.),
        oklch(0.24, 0.06, 34.),
    ],
    contrast_dark: oklch(0.17, 0.03, 40.),
    contrast_light: oklch(0.97, 0.02, 50.),
    light_from: Shade::S600,
};

/// saseon's surface: warm greys in the light shades, cool in the dark.
const WARM_GREY: Palette = Palette {
    shades: [
        oklch(0.97, 0.003, 106.),
        oklch(0.94, 0.003, 106.),
        oklch(0.87, 0.003, 106.),
        oklch(0.83, 0.003, 106.),
        oklch(0.71, 0., 0.),
        oklch(0.63, 0.008, 286.),
        oklch(0.47, 0.008, 286.),
        oklch(0.42, 0.012, 286.),
        oklch(0.27, 0.008, 286.),
        oklch(0.22, 0.007, 286.),
        oklch(0.16, 0.004, 286.),
    ],
    contrast_dark: oklch(0.16, 0.004, 286.),
    contrast_light: oklch(0.97, 0.003, 106.),
    light_from: Shade::S500,
};

/// A green for what went well.
const GREEN: Palette = Palette {
    shades: [
        oklch(0.98, 0.018, 156.),
        oklch(0.96, 0.043, 157.),
        oklch(0.93, 0.081, 156.),
        oklch(0.87, 0.136, 154.),
        oklch(0.8, 0.182, 152.),
        oklch(0.72, 0.192, 150.),
        oklch(0.63, 0.17, 149.),
        oklch(0.53, 0.137, 150.),
        oklch(0.45, 0.108, 151.),
        oklch(0.39, 0.09, 153.),
        oklch(0.27, 0.063, 153.),
    ],
    contrast_dark: oklch(0.27, 0.063, 153.),
    contrast_light: oklch(0.98, 0.018, 156.),
    light_from: Shade::S700,
};

/// A yellow for what asks for a look.
const YELLOW: Palette = Palette {
    shades: [
        oklch(0.99, 0.026, 102.),
        oklch(0.97, 0.069, 103.),
        oklch(0.95, 0.124, 102.),
        oklch(0.91, 0.166, 98.),
        oklch(0.86, 0.173, 92.),
        oklch(0.8, 0.162, 86.),
        oklch(0.68, 0.142, 76.),
        oklch(0.55, 0.121, 66.),
        oklch(0.48, 0.103, 62.),
        oklch(0.42, 0.09, 58.),
        oklch(0.29, 0.064, 54.),
    ],
    contrast_dark: oklch(0.29, 0.064, 54.),
    contrast_light: oklch(0.99, 0.026, 102.),
    light_from: Shade::S700,
};

/// A red for what failed.
const RED: Palette = Palette {
    shades: [
        oklch(0.97, 0.013, 17.),
        oklch(0.94, 0.03, 18.),
        oklch(0.88, 0.059, 18.),
        oklch(0.81, 0.103, 20.),
        oklch(0.71, 0.166, 22.),
        oklch(0.64, 0.208, 25.),
        oklch(0.58, 0.215, 27.),
        oklch(0.51, 0.19, 28.),
        oklch(0.44, 0.161, 27.),
        oklch(0.4, 0.133, 26.),
        oklch(0.26, 0.089, 26.),
    ],
    contrast_dark: oklch(0.26, 0.089, 26.),
    contrast_light: oklch(0.97, 0.013, 17.),
    light_from: Shade::S600,
};

/// silseon's signal: blue, with the ink as its dark text.
const BLUE: Palette = Palette {
    shades: [
        oklch(0.97, 0.014, 255.),
        oklch(0.93, 0.032, 256.),
        oklch(0.88, 0.057, 254.),
        oklch(0.81, 0.096, 252.),
        oklch(0.71, 0.143, 255.),
        oklch(0.62, 0.188, 260.),
        oklch(0.55, 0.215, 263.),
        oklch(0.49, 0.217, 264.),
        oklch(0.42, 0.181, 266.),
        oklch(0.38, 0.138, 266.),
        oklch(0.28, 0.087, 268.),
    ],
    contrast_dark: oklch(0.18, 0.004, 264.),
    contrast_light: oklch(0.97, 0.014, 255.),
    light_from: Shade::S600,
};

/// silseon's surface: cool greys.
const COOL_GREY: Palette = Palette {
    shades: [
        oklch(0.97, 0.003, 286.),
        oklch(0.95, 0.004, 286.),
        oklch(0.93, 0.007, 286.),
        oklch(0.91, 0.007, 286.),
        oklch(0.74, 0.018, 277.),
        oklch(0.63, 0.018, 276.),
        oklch(0.51, 0.018, 274.),
        oklch(0.4, 0.023, 269.),
        oklch(0.3, 0.015, 269.),
        oklch(0.23, 0.008, 264.),
        oklch(0.18, 0.004, 264.),
    ],
    contrast_dark: oklch(0.18, 0.004, 264.),
    contrast_light: oklch(0.97, 0.003, 286.),
    light_from: Shade::S600,
};

/// An emerald for what went well.
const EMERALD: Palette = Palette {
    shades: [
        oklch(0.98, 0.021, 166.),
        oklch(0.95, 0.051, 163.),
        oklch(0.9, 0.09, 164.),
        oklch(0.85, 0.13, 165.),
        oklch(0.77, 0.154, 163.),
        oklch(0.7, 0.149, 162.),
        oklch(0.6, 0.127, 163.),
        oklch(0.51, 0.105, 166.),
        oklch(0.43, 0.086, 167.),
        oklch(0.38, 0.073, 169.),
        oklch(0.26, 0.049, 173.),
    ],
    contrast_dark: oklch(0.26, 0.049, 173.),
    contrast_light: oklch(0.98, 0.021, 166.),
    light_from: Shade::S700,
};

/// An amber for what asks for a look.
const AMBER: Palette = Palette {
    shades: [
        oklch(0.99, 0.016, 95.),
        oklch(0.96, 0.058, 96.),
        oklch(0.92, 0.115, 96.),
        oklch(0.88, 0.153, 92.),
        oklch(0.84, 0.164, 84.),
        oklch(0.77, 0.165, 70.),
        oklch(0.67, 0.157, 58.),
        oklch(0.56, 0.146, 49.),
        oklch(0.47, 0.125, 46.),
        oklch(0.41, 0.105, 46.),
        oklch(0.28, 0.074, 46.),
    ],
    contrast_dark: oklch(0.28, 0.074, 46.),
    contrast_light: oklch(0.99, 0.016, 95.),
    light_from: Shade::S700,
};

/// gwangseon's signal: a bright amber at 400 for the dark look, deeper from 500 on for the light, with the ink as its dark text.
const BRIGHT_AMBER: Palette = Palette {
    shades: [
        oklch(0.97, 0.021, 72.),
        oklch(0.95, 0.038, 72.),
        oklch(0.92, 0.062, 72.),
        oklch(0.87, 0.104, 72.),
        oklch(0.81, 0.158, 72.),
        oklch(0.66, 0.141, 72.),
        oklch(0.58, 0.124, 72.),
        oklch(0.5, 0.107, 72.),
        oklch(0.42, 0.09, 72.),
        oklch(0.35, 0.076, 72.),
        oklch(0.27, 0.059, 72.),
    ],
    contrast_dark: oklch(0.15, 0.002, 286.),
    contrast_light: oklch(0.97, 0.021, 72.),
    light_from: Shade::S700,
};

/// A pale ice blue, gwangseon's second signal.
const ICE: Palette = Palette {
    shades: [
        oklch(0.97, 0.014, 236.),
        oklch(0.96, 0.022, 236.),
        oklch(0.93, 0.039, 236.),
        oklch(0.88, 0.068, 236.),
        oklch(0.82, 0.104, 236.),
        oklch(0.73, 0.114, 236.),
        oklch(0.63, 0.111, 236.),
        oklch(0.54, 0.101, 236.),
        oklch(0.45, 0.086, 236.),
        oklch(0.36, 0.071, 236.),
        oklch(0.27, 0.051, 236.),
    ],
    contrast_dark: oklch(0.27, 0.051, 236.),
    contrast_light: oklch(0.97, 0.014, 236.),
    light_from: Shade::S700,
};

/// A pale mint, gwangseon's third signal.
const MINT: Palette = Palette {
    shades: [
        oklch(0.97, 0.01, 183.),
        oklch(0.96, 0.023, 183.),
        oklch(0.94, 0.043, 183.),
        oklch(0.91, 0.065, 183.),
        oklch(0.86, 0.079, 183.),
        oklch(0.76, 0.086, 183.),
        oklch(0.66, 0.084, 183.),
        oklch(0.56, 0.076, 183.),
        oklch(0.46, 0.065, 183.),
        oklch(0.37, 0.053, 183.),
        oklch(0.27, 0.039, 183.),
    ],
    contrast_dark: oklch(0.27, 0.039, 183.),
    contrast_light: oklch(0.97, 0.01, 183.),
    light_from: Shade::S700,
};

/// A pale leaf green for what went well.
const LEAF: Palette = Palette {
    shades: [
        oklch(0.97, 0.018, 130.),
        oklch(0.95, 0.041, 130.),
        oklch(0.91, 0.076, 130.),
        oklch(0.86, 0.114, 130.),
        oklch(0.8, 0.139, 130.),
        oklch(0.71, 0.152, 130.),
        oklch(0.62, 0.147, 130.),
        oklch(0.53, 0.133, 130.),
        oklch(0.44, 0.114, 130.),
        oklch(0.36, 0.094, 130.),
        oklch(0.27, 0.068, 130.),
    ],
    contrast_dark: oklch(0.27, 0.068, 130.),
    contrast_light: oklch(0.97, 0.018, 130.),
    light_from: Shade::S700,
};

/// A pale sand for what asks for a look.
const SAND: Palette = Palette {
    shades: [
        oklch(0.97, 0.014, 75.),
        oklch(0.95, 0.031, 75.),
        oklch(0.91, 0.057, 75.),
        oklch(0.85, 0.086, 75.),
        oklch(0.78, 0.106, 75.),
        oklch(0.7, 0.115, 75.),
        oklch(0.61, 0.111, 75.),
        oklch(0.52, 0.101, 75.),
        oklch(0.43, 0.086, 75.),
        oklch(0.36, 0.071, 75.),
        oklch(0.27, 0.052, 75.),
    ],
    contrast_dark: oklch(0.27, 0.052, 75.),
    contrast_light: oklch(0.97, 0.014, 75.),
    light_from: Shade::S700,
};

/// A pale rose for what failed.
const ROSE: Palette = Palette {
    shades: [
        oklch(0.97, 0.015, 10.),
        oklch(0.93, 0.036, 10.),
        oklch(0.88, 0.065, 10.),
        oklch(0.81, 0.11, 10.),
        oklch(0.72, 0.159, 10.),
        oklch(0.65, 0.173, 10.),
        oklch(0.57, 0.168, 10.),
        oklch(0.49, 0.152, 10.),
        oklch(0.41, 0.13, 10.),
        oklch(0.35, 0.107, 10.),
        oklch(0.27, 0.078, 10.),
    ],
    contrast_dark: oklch(0.27, 0.078, 10.),
    contrast_light: oklch(0.97, 0.015, 10.),
    light_from: Shade::S600,
};

/// gwangseon's surface: paper in the light shades, ink in the dark.
const INK_PAPER: Palette = Palette {
    shades: [
        oklch(0.98, 0.002, 107.),
        oklch(0.94, 0.008, 114.),
        oklch(0.91, 0.01, 120.),
        oklch(0.87, 0.012, 129.),
        oklch(0.66, 0.003, 248.),
        oklch(0.56, 0.003, 248.),
        oklch(0.45, 0.002, 203.),
        oklch(0.3, 0.009, 286.),
        oklch(0.24, 0.006, 286.),
        oklch(0.2, 0.004, 286.),
        oklch(0.15, 0.002, 286.),
    ],
    contrast_dark: oklch(0.15, 0.002, 286.),
    contrast_light: oklch(0.98, 0.002, 107.),
    light_from: Shade::S500,
};

/// The colours every part draws with: one scheme's tokens in one look. Set one as a GPUI global, and a new one when the
/// look changes. Only the tokens a part reads today are here; the others of the draft come with the part that needs
/// them, and [`Theme::pair`] gives the rest of the scheme.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    /// The scheme the tokens are paired out of.
    pub scheme: &'static Scheme,
    /// Which shade of each pair the tokens took.
    pub mode: ThemeMode,
    /// What lies under the window: the page around it.
    pub ground: Hsla,
    /// The surface of a window and its boxes.
    pub panel: Hsla,
    /// A step off the panel: what a control on the panel fills with under the pointer.
    pub panel2: Hsla,
    /// Text and lines that matter: the strongest colour on the panel.
    pub ink: Hsla,
    /// The draft's `--muted` (surface 600 in light, 400 in dark): icons and the text that matters less.
    pub muted: Hsla,
    /// A thin line that divides or edges a box, and a control's line while it is off: surface 500 in both looks, so it
    /// stands 3:1 off the panel in every scheme.
    pub hair: Hsla,
    /// The draft's `--faint`: the line of a box that only says something, quieter than `hair`.
    pub faint: Hsla,
    /// The one colour that calls the eye: what is on, chosen or new.
    pub accent: Hsla,
    /// The filled surface of a notice: the ink colour, so it stands out from the panel.
    pub plate: Hsla,
    /// Text and lines on the plate.
    pub onplate: Hsla,
    /// Text and lines on the accent.
    pub onaccent: Hsla,
    /// The accent dark enough in light, and light enough in dark, to be read as text on the panel and to stand 3:1 as a
    /// line on `panel2`, where the accent itself is too light: a link, what is under way, the chosen cell of a row under
    /// the pointer.
    pub signal: Hsla,
    /// The focus ring, the keyboard's mark round the control it is on: the accent, a step darker in light, so it stands
    /// 3:1 on `panel2` as well as on the panel in every scheme. saseon's own parts and the behaviour layer under them draw
    /// it in this one colour.
    pub ring: Hsla,
    /// What went well, as text or a line on the panel, and the fill of a notice that says so.
    pub success: Hsla,
    /// Text and lines on `success`.
    pub onsuccess: Hsla,
    /// What asks for a look, as text or a line on the panel, and the fill of a notice that says so.
    pub warning: Hsla,
    /// Text and lines on `warning`.
    pub onwarning: Hsla,
    /// What failed, as text or a line on the panel, and the fill of a notice that says so.
    pub error: Hsla,
    /// Text and lines on `error`.
    pub onerror: Hsla,
    /// What is chosen in a text field, behind the ink.
    pub selection: Hsla,
    /// What a floating notice casts under it: the draft's `rgb(0 0 0 / 0.25)`, the same in both looks.
    pub shadow: Hsla,
    /// What the ask dialog casts under it: the draft's `rgb(0 0 0 / 0.35)`, the same in both looks.
    pub deep_shadow: Hsla,
}

impl Global for Theme {}

impl Theme {
    /// What covers a filled cell under the pointer while something is being placed: the draft's black/60, the same in
    /// both looks.
    pub const VEIL: Hsla = Hsla {
        h: 0.,
        s: 0.,
        l: 0.,
        a: 0.6,
    };

    /// The cross drawn on the veil: white, the same in both looks.
    pub const ON_VEIL: Hsla = Hsla {
        h: 0.,
        s: 0.,
        l: 1.,
        a: 1.,
    };

    /// The tokens of `scheme` in `mode`, paired the way `web/line.css` pairs them: each takes its first shade in light
    /// and its second in dark.
    pub fn new(scheme: &'static Scheme, mode: ThemeMode) -> Self {
        let pick = |light, dark| match mode {
            ThemeMode::Light => light,
            ThemeMode::Dark => dark,
        };
        let surface = |light, dark| scheme.color(Role::Surface, pick(light, dark));
        let primary = |light, dark| scheme.color(Role::Primary, pick(light, dark));
        let on_primary = |light, dark| scheme.contrast(Role::Primary, pick(light, dark));
        let success = |light, dark| scheme.color(Role::Success, pick(light, dark));
        let on_success = |light, dark| scheme.contrast(Role::Success, pick(light, dark));
        let warning = |light, dark| scheme.color(Role::Warning, pick(light, dark));
        let on_warning = |light, dark| scheme.contrast(Role::Warning, pick(light, dark));
        let error = |light, dark| scheme.color(Role::Error, pick(light, dark));
        let on_error = |light, dark| scheme.contrast(Role::Error, pick(light, dark));
        Self {
            scheme,
            mode,
            ground: surface(Shade::S200, Shade::S950),
            panel: surface(Shade::S50, Shade::S900),
            panel2: surface(Shade::S100, Shade::S800),
            ink: surface(Shade::S950, Shade::S50),
            muted: surface(Shade::S600, Shade::S400),
            hair: surface(Shade::S500, Shade::S500),
            faint: surface(Shade::S300, Shade::S800),
            accent: primary(Shade::S500, Shade::S400),
            plate: surface(Shade::S950, Shade::S50),
            onplate: surface(Shade::S50, Shade::S950),
            onaccent: on_primary(Shade::S500, Shade::S400),
            signal: primary(Shade::S700, Shade::S400),
            ring: primary(Shade::S600, Shade::S400),
            success: success(Shade::S800, Shade::S400),
            onsuccess: on_success(Shade::S800, Shade::S400),
            warning: warning(Shade::S800, Shade::S400),
            onwarning: on_warning(Shade::S800, Shade::S400),
            error: error(Shade::S700, Shade::S400),
            onerror: on_error(Shade::S700, Shade::S400),
            selection: primary(Shade::S200, Shade::S800),
            shadow: gpui::black().opacity(0.25),
            deep_shadow: gpui::black().opacity(0.35),
        }
    }

    /// A colour that follows the look, Skeleton's pairing `--color-{role}-{light}-{dark}`: the `light` shade in light
    /// and the `dark` shade in dark. It is for what no token names, a status for one:
    /// `theme.pair(Role::Error, Shade::S600, Shade::S400)`.
    pub fn pair(&self, role: Role, light: Shade, dark: Shade) -> Hsla {
        self.scheme.color(
            role,
            match self.mode {
                ThemeMode::Light => light,
                ThemeMode::Dark => dark,
            },
        )
    }

    /// The colour of text on [`Theme::pair`] of the same shades: Skeleton's `--color-{role}-contrast-{shade}` for the
    /// shade the look takes.
    pub fn on_pair(&self, role: Role, light: Shade, dark: Shade) -> Hsla {
        self.scheme.contrast(
            role,
            match self.mode {
                ThemeMode::Light => light,
                ThemeMode::Dark => dark,
            },
        )
    }

    /// The hover colour of a filled control: a clear step, not a hint. Colour moves toward the ink (darker in light,
    /// lighter in dark); the plate, which is the ink, moves toward the panel instead.
    pub fn hover(&self, color: Hsla) -> Hsla {
        if color == self.plate {
            color.blend(self.panel.opacity(0.22))
        } else {
            color.blend(self.ink.opacity(0.18))
        }
    }
}

/// The colours of a command that destroys, as a `button::Button` with `ButtonVariants::danger` draws it: shades of the
/// error role that follow the look, read with [`Theme::danger`]. The words on a fill are `onplate`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Danger {
    /// The words, icon and line of one that is not filled: error 800 in light and 400 in dark, so they read on the panel,
    /// `panel2` and the ground alike, where `error` (700) is too light on the ground.
    Tone,
    /// The fill: error 800 and 200. An outlined one fills with it under the pointer, a filled one or one that is on at
    /// rest; a guard armed and a close key under the pointer too.
    Fill,
    /// The fill under the pointer, a step toward the panel as the plate's is: error 700 and 400.
    Lit,
    /// The fill held down, toward the ink as a held button's plate is: error 950 and 50.
    Held,
}

impl Theme {
    /// The colour `danger` names in this theme.
    pub(crate) fn danger(&self, danger: Danger) -> Hsla {
        match danger {
            Danger::Tone => self.pair(Role::Error, Shade::S800, Shade::S400),
            Danger::Fill => self.pair(Role::Error, Shade::S800, Shade::S200),
            Danger::Lit => self.pair(Role::Error, Shade::S700, Shade::S400),
            Danger::Held => self.pair(Role::Error, Shade::S950, Shade::S50),
        }
    }
}

/// The theme as the behaviour layer under the parts (GPUI Kit's `gpui-base`) takes it: its look, and its eighteen
/// colours, each given the token of saseon's that does the same work. The layer names them as shadcn does; it draws a
/// few itself (text, a link, a line, the focus ring, a selection) and leaves the rest to the parts drawn on it.
impl Theme {
    /// Light or dark, for the behaviour layer.
    fn base_appearance(&self) -> gpui_base::ThemeAppearance {
        match self.mode {
            ThemeMode::Light => gpui_base::ThemeAppearance::Light,
            ThemeMode::Dark => gpui_base::ThemeAppearance::Dark,
        }
    }

    /// The behaviour layer's colours. The panel is its ground and its raised surface, with the ink on it; a step off the
    /// panel, `panel2`, is its quieter fills (secondary, muted, accent: a control under the pointer); `muted` its quieter
    /// text; `signal` its primary, which it draws a link in, with the colour of text on those shades; the danger fill its
    /// destructive, with `onplate`; `hair` its lines; `ring` its focus ring, as saseon draws one; and `selection`.
    fn base_colors(&self) -> gpui_base::ColorTokens {
        // Kit's own colours for the look under saseon's, so a colour a later Kit adds is the look's.
        let mut colors = match self.mode {
            ThemeMode::Light => gpui_base::ColorTokens::light(),
            ThemeMode::Dark => gpui_base::ColorTokens::dark(),
        };
        colors.background = self.panel;
        colors.foreground = self.ink;
        colors.surface = self.panel;
        colors.surface_foreground = self.ink;
        colors.primary = self.signal;
        // The shades `signal` takes.
        colors.primary_foreground = self.on_pair(Role::Primary, Shade::S700, Shade::S400);
        colors.secondary = self.panel2;
        colors.secondary_foreground = self.ink;
        colors.muted = self.panel2;
        colors.muted_foreground = self.muted;
        colors.accent = self.panel2;
        colors.accent_foreground = self.ink;
        colors.destructive = self.danger(Danger::Fill);
        colors.destructive_foreground = self.onplate;
        colors.border = self.hair;
        colors.input = self.hair;
        colors.ring = self.ring;
        colors.selection = self.selection;
        colors
    }
}

/// Hands `theme` to the behaviour layer, which then draws in its look and colours. It changes nothing where the layer
/// has them already, or where [`crate::init`] has not started it.
fn hand_to_base(theme: &Theme, cx: &mut App) {
    let (appearance, colors) = (theme.base_appearance(), theme.base_colors());
    let Some(base) = cx.try_global::<gpui_base::Theme>() else {
        return;
    };
    if base.appearance == appearance && base.tokens.colors == colors {
        return;
    }
    let base = cx.global_mut::<gpui_base::Theme>();
    base.appearance = appearance;
    base.tokens.colors = colors;
}

/// Keeps the behaviour layer in the app's theme from now on: in the one set now, if any, and in each one set after,
/// however it is set ([`Theme::sync_system_appearance`], [`Theme::change`], or the app's own `set_global`). [`crate::init`] calls it once.
pub(crate) fn keep_base_in_theme(cx: &mut App) {
    if let Some(theme) = cx.try_global::<Theme>().copied() {
        hand_to_base(&theme, cx);
    }
    cx.observe_global::<Theme>(|cx| {
        if let Some(theme) = cx.try_global::<Theme>().copied() {
            hand_to_base(&theme, cx);
        }
    })
    .detach();
}

/// The colour of text or of a thin line, by what it says rather than by its value: a part takes it from the theme with
/// [`Theme::tone`], so an app names what a line is and never writes a colour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    /// `ink`: text and lines that matter.
    Ink,
    /// `muted`: details, and the text that matters less.
    Muted,
    /// `hair`: a line that divides or edges a box. Not for text.
    Hair,
    /// `faint`: the quieter line of a box that only says something. Not for text.
    Faint,
    /// `accent`: a line or mark that calls the eye on the panel. Not for text; `Signal` is the accent for text.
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
    /// [`Theme::ON_VEIL`]: text on the veil.
    OnVeil,
}

/// What a box is filled with. Each fill carries the colour of what is written on it, so a box and its text never
/// disagree: [`Theme::fill`] gives both.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
    /// [`Theme::VEIL`], with [`Theme::ON_VEIL`]: what covers a picture, and the scrim under a dialog.
    Veil,
}

impl Theme {
    /// The colour `tone` names in this theme.
    pub fn tone(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Ink => self.ink,
            Tone::Muted => self.muted,
            Tone::Hair => self.hair,
            Tone::Faint => self.faint,
            Tone::Accent => self.accent,
            Tone::Signal => self.signal,
            Tone::Success => self.success,
            Tone::Warning => self.warning,
            Tone::Error => self.error,
            Tone::OnPlate => self.onplate,
            Tone::OnAccent => self.onaccent,
            Tone::OnVeil => Self::ON_VEIL,
        }
    }

    /// The colour of `fill` in this theme, and the colour of text on it.
    pub fn fill(&self, fill: Fill) -> (Hsla, Hsla) {
        match fill {
            Fill::Ground => (self.ground, self.ink),
            Fill::Panel => (self.panel, self.ink),
            Fill::Panel2 => (self.panel2, self.ink),
            Fill::Plate => (self.plate, self.onplate),
            Fill::Accent => (self.accent, self.onaccent),
            Fill::Success => (self.success, self.onsuccess),
            Fill::Warning => (self.warning, self.onwarning),
            Fill::Error => (self.error, self.onerror),
            Fill::Selection => (self.selection, self.ink),
            Fill::Veil => (Self::VEIL, Self::ON_VEIL),
        }
    }
}

/// The look the app holds whatever the system's, set by [`Theme::sync_system_appearance`] and [`Theme::change`]; `None`
/// follows the system.
struct Held(Option<ThemeMode>);

impl Global for Held {}

/// Sets `scheme`'s theme for the look held, or for the window's when none is.
fn set_theme(scheme: &'static Scheme, window: &Window, cx: &mut App) {
    let mode = cx
        .global::<Held>()
        .0
        .unwrap_or_else(|| window.appearance().into());
    cx.set_global(Theme::new(scheme, mode));
}

/// Setting the theme, by GPUI Kit's names: from the system's look and as it changes, or held in a look of the app's.
impl Theme {
    /// Sets `scheme`'s theme for the window's look now, and again each time the system's look changes, drawing the
    /// window again. `hold` is the look the app holds whatever the system's, `None` to follow the system;
    /// [`Theme::change`] changes it later.
    pub fn sync_system_appearance(
        scheme: &'static Scheme,
        hold: Option<ThemeMode>,
        window: &mut Window,
        cx: &mut App,
    ) {
        cx.set_global(Held(hold));
        set_theme(scheme, window, cx);
        window
            .observe_window_appearance(move |window, cx| {
                set_theme(scheme, window, cx);
                window.refresh();
            })
            .detach();
    }

    /// Holds `mode` whatever the system's, or with `None` lets go so the theme follows the window's look again, and
    /// draws every window again. It keeps the scheme [`Theme::sync_system_appearance`] set, for an app that lets its
    /// people choose light, dark or the system's look while it runs.
    ///
    /// # Panics
    ///
    /// Before [`Theme::sync_system_appearance`] has set a theme.
    pub fn change(mode: Option<ThemeMode>, window: &mut Window, cx: &mut App) {
        let scheme = cx.theme().scheme;
        cx.set_global(Held(mode));
        set_theme(scheme, window, cx);
        cx.refresh_windows();
    }
}

/// The theme the app has set, read from anywhere the app is: `cx.theme()`. GPUI Kit's name for reading it.
pub trait ActiveTheme {
    /// The theme set as the app's global.
    ///
    /// # Panics
    ///
    /// Before the app has set a theme.
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    #[inline]
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}

/// Draws `element` and everything in it in `mode`, whatever the app's: a player or a picture-in-picture that stays dark
/// in a light window. The scheme stays the app's.
///
/// Every part reads the theme from the app's global while it is laid out and drawn; the wrapper puts the theme of
/// `mode` there for that time, and the app's back after. So a part inside takes the colours of `mode` at rest, under
/// the pointer and in the commands it runs; one that reads the global later, outside a frame, finds the app's. The
/// behaviour layer under the parts takes `mode` for that time too. An app that observes the theme global hears each
/// change of a frame; it can watch its look instead.
///
/// ```
/// # use gpui::{IntoElement, ParentElement as _, div};
/// use saseon::theme::{ThemeMode, in_mode};
/// use saseon::button::{Button, ButtonVariants as _};
///
/// # fn view() -> impl IntoElement {
/// div().child(in_mode(ThemeMode::Dark, Button::new("play", "Play").plate()))
/// # }
/// ```
pub fn in_mode<E: IntoElement>(mode: ThemeMode, element: E) -> InMode<E::Element> {
    InMode {
        mode,
        element: element.into_element(),
    }
}

/// An element drawn in a look of its own: see [`in_mode`].
pub struct InMode<E> {
    mode: ThemeMode,
    element: E,
}

impl<E> InMode<E> {
    /// Runs `draw` with the theme of this look in the app's global, and puts the app's back after.
    fn within<R>(
        &mut self,
        window: &mut Window,
        cx: &mut App,
        draw: impl FnOnce(&mut E, &mut Window, &mut App) -> R,
    ) -> R {
        let outer = *cx.theme();
        if outer.mode == self.mode {
            return draw(&mut self.element, window, cx);
        }
        let inner = Theme::new(outer.scheme, self.mode);
        cx.set_global(inner);
        hand_to_base(&inner, cx);
        let drawn = draw(&mut self.element, window, cx);
        cx.set_global(outer);
        hand_to_base(&outer, cx);
        drawn
    }
}

impl<E: Element> Element for InMode<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.element.id()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.element.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.within(window, cx, |element, window, cx| {
            element.request_layout(id, inspector_id, window, cx)
        })
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.within(window, cx, |element, window, cx| {
            element.prepaint(id, inspector_id, bounds, request_layout, window, cx)
        })
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.within(window, cx, |element, window, cx| {
            element.paint(
                id,
                inspector_id,
                bounds,
                request_layout,
                prepaint,
                window,
                cx,
            );
        });
    }

    fn a11y_role(&self) -> Option<accesskit::Role> {
        self.element.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.element.write_a11y_info(node);
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut gpui::A11ySubtreeBuilder,
    ) {
        self.element.a11y_synthetic_children(prepaint, builder);
    }
}

#[cfg(test)]
mod in_mode_tests {
    use gpui::{
        AppContext as _, Context, InteractiveElement as _, ParentElement as _, Render, Styled as _,
        TestAppContext, VisualTestContext, div, px, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::button::Button;
    use crate::button::ButtonVariants as _;
    use crate::styled::ThemeStyled as _;
    use crate::test::{self, SceneTest};

    /// A light window with a dark player in it, and a button after it that is light again.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .flex()
                .gap(px(8.))
                .p(px(8.))
                .fill(Fill::Ground, &theme)
                .child(Button::new("before", "Before").on_click(|_, _, _| {}))
                .child(in_mode(
                    ThemeMode::Dark,
                    div()
                        .id("player")
                        .relative()
                        .p(px(8.))
                        .child(Player)
                        .child(Button::new("play", "Play").plate().on_click(|_, _, _| {})),
                ))
                .child(Button::new("after", "After").on_click(|_, _, _| {}))
        }
    }

    /// Reads the theme when it renders, as every part does: the player's ground.
    #[derive(gpui::IntoElement)]
    struct Player;

    impl gpui::RenderOnce for Player {
        fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
            let theme = *cx.theme();
            div().absolute().inset_0().fill(Fill::Ground, &theme)
        }
    }

    #[test]
    fn a_subtree_draws_dark_in_a_light_window_and_the_rest_stays_light() {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let frame = scene.draw(size(px(300.), px(68.)), |_, cx| cx.new(|_| Probe));
        insta::assert_snapshot!("scene_dark_in_light", frame);
        assert_eq!(
            scene.app().update(|cx| cx.theme().mode),
            ThemeMode::Light,
            "the app's theme is back after the frame"
        );
    }

    /// What the behaviour layer drew in, as each canvas found it while laid out and while drawn.
    type Seen = std::rc::Rc<std::cell::RefCell<Vec<(&'static str, gpui_base::ThemeAppearance)>>>;

    /// A canvas outside a dark subtree and one inside, each writing down the behaviour layer's look as it draws.
    struct BaseProbe {
        seen: Seen,
    }

    impl BaseProbe {
        fn canvas(&self, prepaint: &'static str, paint: &'static str) -> impl IntoElement {
            let (laid, drawn) = (self.seen.clone(), self.seen.clone());
            gpui::canvas(
                move |_, _, cx| {
                    laid.borrow_mut()
                        .push((prepaint, gpui_base::Theme::global(cx).appearance));
                },
                move |_, (), _, cx| {
                    drawn
                        .borrow_mut()
                        .push((paint, gpui_base::Theme::global(cx).appearance));
                },
            )
            .size(px(10.))
        }
    }

    impl Render for BaseProbe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .child(self.canvas("before laid out", "before drawn"))
                .child(in_mode(
                    ThemeMode::Dark,
                    div().child(self.canvas("inside laid out", "inside drawn")),
                ))
                .child(self.canvas("after laid out", "after drawn"))
        }
    }

    #[gpui::test]
    fn the_behaviour_layer_takes_the_subtrees_look_and_the_apps_after(cx: &mut TestAppContext) {
        use gpui_base::ThemeAppearance::{Dark, Light};

        cx.update(crate::init);
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let seen = Seen::default();
        let (_probe, window) = cx.add_window_view({
            let seen = seen.clone();
            move |_, _| BaseProbe { seen }
        });
        window.run_until_parked();
        let mut seen = seen.take();
        seen.sort_unstable_by_key(|(what, _)| *what);
        seen.dedup();
        assert_eq!(
            seen,
            [
                ("after drawn", Light),
                ("after laid out", Light),
                ("before drawn", Light),
                ("before laid out", Light),
                ("inside drawn", Dark),
                ("inside laid out", Dark),
            ]
        );
        let light = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        assert_eq!(
            window.update(|_, cx| {
                let base = gpui_base::Theme::global(cx);
                (base.appearance, base.tokens.colors)
            }),
            (light.base_appearance(), light.base_colors()),
            "the app's look is back after the frame"
        );
    }

    #[gpui::test]
    fn a_subtree_in_its_own_look_reads_as_before(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_dark_in_light",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["before", "play", "after"])
            )
        );
    }
}

/// The font of names and titles.
pub const DISPLAY: &str = "Chakra Petch";

/// The font of the words a control says: option titles.
pub const SANS: &str = "Inter Tight";

/// The font of the small upper-case lines under a name.
pub const MONO: &str = "JetBrains Mono";

#[cfg(test)]
mod tests {
    use std::collections::{BTreeSet, HashMap};

    use super::*;
    use crate::draw::FAINT_RING;
    use crate::test::{self, Need, Pair, ROLES, SHADES};

    const LOOKS: [(ThemeMode, &str); 2] = [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")];

    /// Each scheme's web side, as `web/themes/` writes it.
    const WEB: [(&Scheme, &str); 3] = [
        (&Scheme::SASEON, include_str!("../web/themes/saseon.css")),
        (&Scheme::SILSEON, include_str!("../web/themes/silseon.css")),
        (
            &Scheme::GWANGSEON,
            include_str!("../web/themes/gwangseon.css"),
        ),
    ];

    /// The tokens every part reads on the web, paired the way `Theme::new` pairs them.
    const LINE_CSS: &str = include_str!("../web/line.css");

    /// A stylesheet's `--color-…` declarations by name, the name without `--color-`.
    fn declarations(css: &str) -> HashMap<&str, &str> {
        css.lines()
            .filter_map(|line| {
                line.trim()
                    .strip_prefix("--color-")?
                    .strip_suffix(';')?
                    .split_once(": ")
            })
            .collect()
    }

    /// A declared colour, followed through `var(--color-…)` to the `oklch(…)` it comes to.
    fn resolve(declared: &HashMap<&str, &str>, name: &str) -> Oklch {
        let value = declared
            .get(name)
            .unwrap_or_else(|| panic!("--color-{name} is declared"));
        if let Some(other) = value
            .strip_prefix("var(--color-")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            return resolve(declared, other);
        }
        let numbers: Vec<f32> = value
            .strip_prefix("oklch(")
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or_else(|| panic!("--color-{name} is a var or an oklch, not {value}"))
            .split(' ')
            .map(|number| number.parse().expect("oklch takes numbers"))
            .collect();
        let [l, c, h] = *numbers.as_slice() else {
            panic!("--color-{name} has three numbers");
        };
        oklch(l, c, h)
    }

    #[test]
    fn the_web_writes_each_scheme_in_the_same_numbers() {
        assert_eq!(
            WEB.map(|(scheme, _)| scheme.name),
            Scheme::ALL.map(Scheme::name)
        );
        for (scheme, css) in WEB {
            let name = scheme.name;
            assert!(
                css.contains(&format!("[data-theme=\"{name}\"]")),
                "{name}.css is taken with data-theme=\"{name}\""
            );
            let declared = declarations(css);
            assert_eq!(
                declared.len(),
                ROLES.len() * (2 * SHADES.len() + 2),
                "{name}.css declares the seven roles' shades and contrasts, and nothing else"
            );
            for (role, role_name) in ROLES {
                let palette = scheme.palette(role);
                for (shade, number) in SHADES {
                    assert_eq!(
                        resolve(&declared, &format!("{role_name}-{number}")),
                        palette.shade(shade),
                        "{name}: --color-{role_name}-{number}"
                    );
                    assert_eq!(
                        resolve(&declared, &format!("{role_name}-contrast-{number}")),
                        palette.contrast(shade),
                        "{name}: --color-{role_name}-contrast-{number}"
                    );
                }
            }
        }
    }

    /// A token of `line.css`: the role it is taken from, whether it is that role's contrast colour, and the shade it takes
    /// in light and in dark.
    struct CssToken<'a> {
        name: &'a str,
        role: Role,
        contrast: bool,
        light: Shade,
        dark: Shade,
    }

    /// A hover colour of `line.css`: `color-mix(in oklab, var(--{base}) {percent}%, var(--{other}))`.
    struct CssMix<'a> {
        name: &'a str,
        base: &'a str,
        percent: u8,
        other: &'a str,
    }

    fn role_named(name: &str) -> Role {
        let Some((role, _)) = ROLES.into_iter().find(|(_, role_name)| *role_name == name) else {
            panic!("line.css takes a role Skeleton has, not {name}")
        };
        role
    }

    fn shade_numbered(number: &str) -> Shade {
        let Some((shade, _)) = SHADES
            .into_iter()
            .find(|(_, shade_number)| shade_number.to_string() == number)
        else {
            panic!("line.css takes a shade Skeleton has, not {number}")
        };
        shade
    }

    /// `{role}-{shade}` or `{role}-contrast-{shade}`, out of `var(--color-…)`.
    fn one_shade(value: &str) -> (Role, bool, Shade) {
        let name = value
            .trim()
            .strip_prefix("var(--color-")
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or_else(|| panic!("a side of light-dark is a var(--color-…), not {value}"));
        match name.split('-').collect::<Vec<_>>().as_slice() {
            [role, "contrast", shade] => (role_named(role), true, shade_numbered(shade)),
            [role, shade] => (role_named(role), false, shade_numbered(shade)),
            _ => panic!("--color-{name} is a role's shade or its contrast"),
        }
    }

    /// The tokens `line.css` declares on `:root` and `[data-theme]`, and its hover mixes.
    fn line_css() -> (Vec<CssToken<'static>>, Vec<CssMix<'static>>) {
        let block = LINE_CSS
            .split_once(":root,\n[data-theme] {")
            .and_then(|(_, rest)| rest.split_once("\n}"))
            .map(|(block, _)| block)
            .expect("line.css declares its tokens on :root and [data-theme]");
        let (mut tokens, mut mixes) = (Vec::new(), Vec::new());
        for line in block.lines() {
            let Some((name, value)) = line
                .trim()
                .strip_prefix("--")
                .and_then(|rest| rest.strip_suffix(';'))
                .and_then(|rest| rest.split_once(": "))
            else {
                continue;
            };
            if let Some(sides) = value
                .strip_prefix("light-dark(")
                .and_then(|rest| rest.strip_suffix(')'))
            {
                let (light, dark) = sides
                    .split_once(", ")
                    .expect("light-dark takes two colours");
                let ((role, contrast, light), (dark_role, dark_contrast, dark)) =
                    (one_shade(light), one_shade(dark));
                assert!(
                    role == dark_role && contrast == dark_contrast,
                    "--{name} takes one role in light and dark"
                );
                tokens.push(CssToken {
                    name,
                    role,
                    contrast,
                    light,
                    dark,
                });
            } else if let Some(pairing) = value
                .strip_prefix("var(--color-")
                .and_then(|rest| rest.strip_suffix(')'))
            {
                // Skeleton's pairing, `{role}-{light}-{dark}`, or one shade in both looks, `{role}-{shade}`: Skeleton
                // pairs 500 with no other.
                let (role, light, dark) = match pairing.split('-').collect::<Vec<_>>()[..] {
                    [role, light, dark] => (role, light, dark),
                    [role, shade] => (role, shade, shade),
                    _ => panic!(
                        "--{name} is Skeleton's pairing of a role or one of its shades, not {pairing}"
                    ),
                };
                tokens.push(CssToken {
                    name,
                    role: role_named(role),
                    contrast: false,
                    light: shade_numbered(light),
                    dark: shade_numbered(dark),
                });
            } else if let Some(mix) = value
                .strip_prefix("color-mix(in oklab, var(--")
                .and_then(|rest| rest.strip_suffix("))"))
            {
                let (base, rest) = mix.split_once(") ").expect("the mix names its base");
                let (percent, other) = rest
                    .split_once("%, var(--")
                    .expect("the mix gives the base's share and the other colour");
                mixes.push(CssMix {
                    name,
                    base,
                    percent: percent.parse().expect("a share is a whole percent"),
                    other,
                });
            } else {
                panic!("--{name} is light-dark, a pairing or a mix, not {value}");
            }
        }
        (tokens, mixes)
    }

    fn token(theme: &Theme, name: &str) -> Hsla {
        let Some((_, color)) = test::tokens(theme)
            .into_iter()
            .find(|(token_name, _)| *token_name == name)
        else {
            panic!("the theme has a token named {name}")
        };
        color
    }

    #[test]
    fn line_css_pairs_the_tokens_theme_new_pairs_in_light_and_in_dark() {
        let (tokens, mixes) = line_css();
        // The same tokens in both: line.css gives each a shade for light and for dark, and Theme has one field for both.
        let declared: BTreeSet<&str> = tokens.iter().map(|token| token.name).collect();
        let paired: BTreeSet<&str> = test::tokens(&Theme::new(&Scheme::SASEON, ThemeMode::Light))
            .into_iter()
            .map(|(name, _)| name)
            // The shadows and the veil are black and white with an alpha, the same in every scheme and look.
            .filter(|name| !matches!(*name, "shadow" | "deep_shadow" | "veil" | "on_veil"))
            .collect();
        assert_eq!(declared, paired, "line.css and Theme have the same tokens");
        let utilities: BTreeSet<&str> = LINE_CSS
            .lines()
            .filter_map(|line| {
                let (name, value) = line.trim().strip_prefix("--color-")?.split_once(": ")?;
                (value == format!("var(--{name});")).then_some(name)
            })
            .collect();
        assert_eq!(utilities, declared, "Tailwind has a colour for every token");

        for scheme in Scheme::ALL {
            for (look, look_name) in LOOKS {
                let theme = Theme::new(scheme, look);
                for css in &tokens {
                    let shade = match look {
                        ThemeMode::Light => css.light,
                        ThemeMode::Dark => css.dark,
                    };
                    let expected = if css.contrast {
                        scheme.contrast(css.role, shade)
                    } else {
                        scheme.color(css.role, shade)
                    };
                    assert_eq!(
                        token(&theme, css.name),
                        expected,
                        "{} {look_name}: --{} as line.css pairs it",
                        scheme.name,
                        css.name
                    );
                }
                assert_eq!(mixes.len(), 2, "line.css mixes the two hover colours");
                for mix in &mixes {
                    let (base, other) = (token(&theme, mix.base), token(&theme, mix.other));
                    let share = f32::from(100 - mix.percent) / 100.;
                    assert_eq!(
                        theme.hover(base),
                        base.blend(other.opacity(share)),
                        "{} {look_name}: --{} takes {}% of --{}",
                        scheme.name,
                        mix.name,
                        100 - mix.percent,
                        mix.other
                    );
                }
            }
        }
    }

    #[test]
    fn saseon_pairs_to_the_colours_the_line_language_was_drawn_in() {
        let tokens = |theme: Theme| {
            [
                theme.ground,
                theme.panel,
                theme.panel2,
                theme.ink,
                theme.muted,
                theme.hair,
                theme.faint,
                theme.accent,
                theme.plate,
                theme.onplate,
                theme.onaccent,
            ]
            .map(test::hex)
        };
        assert_eq!(
            tokens(Theme::new(&Scheme::SASEON, ThemeMode::Light)),
            [
                "#d4d4d2", "#f5f5f3", "#ebebe9", "#0d0d0f", "#5a5a5f", "#88888e", "#c7c7c5",
                "#ed5f1e", "#0d0d0f", "#f5f5f3", "#1a0b06",
            ]
        );
        assert_eq!(
            tokens(Theme::new(&Scheme::SASEON, ThemeMode::Dark)),
            [
                "#0d0d0f", "#1a1a1e", "#26262a", "#f5f5f3", "#a1a1a1", "#88888e", "#26262a",
                "#fd7f44", "#f5f5f3", "#0d0d0f", "#1a0b06",
            ]
        );
    }

    #[test]
    fn every_scheme_and_look_keeps_its_colour_table() {
        for scheme in Scheme::ALL {
            insta::assert_snapshot!(
                format!("palette_{}", scheme.name),
                test::palette_table(scheme)
            );
            for (look, look_name) in LOOKS {
                insta::assert_snapshot!(
                    format!("tokens_{}_{look_name}", scheme.name),
                    test::token_table(&Theme::new(scheme, look))
                );
            }
        }
    }

    const INK: &str = "ink on panel: text, the switch's line while on, the live ring, a window control's line and sign";
    const INK_HOVER: &str =
        "ink on panel2: a control under the pointer, the chosen side tab's icon";
    const INK_PAGE: &str = "ink on ground: the page";
    const MUTED: &str = "muted on panel: details, micro lines, an option's icon while off, a side tab's icon while not chosen";
    const ONPLATE: &str =
        "onplate on plate: tips and toasts, a window control's sign under the pointer";
    const ONACCENT: &str = "onaccent on accent: the button that goes ahead, icons on the accent, a switch's knob while on, a window control's sign while held down";
    const HAIR: &str =
        "hair on panel: a switch's line and knob while off, the line down a side tab bar";
    const ACCENT: &str = "accent on panel: the new ring, a side tab's dot";
    const RING: &str = "ring on panel: the focus ring";
    const RING_HOVER: &str =
        "ring on panel2: the focus ring round a control under the pointer or chosen";
    const FAINT_RINGS: &str = "muted at 75% on panel: the offline and empty rings";
    const SIGNAL: &str = "signal on panel: a link, what is under way";
    const SIGNAL_HOVER: &str =
        "signal on panel2: a link or a chosen mark under the pointer, the chosen side tab's bar";
    const SUCCESS: &str = "success on panel: what went well";
    const WARNING: &str = "warning on panel: what asks for a look";
    const ERROR: &str = "error on panel: what failed";
    const ON_SUCCESS: &str = "onsuccess on success: a notice of what went well";
    const ON_WARNING: &str = "onwarning on warning: a notice of what asks for a look";
    const ON_ERROR: &str = "onerror on error: a notice of what failed";
    const SELECTION: &str = "ink on selection: what is chosen in a field";
    const ON_VEIL: &str = "on_veil on veil over white: text on a picture";
    const ONPLATE_HOVER: &str =
        "onplate on the plate lightened: a plate button or chosen chip under the pointer";
    const SUCCESS_HOVER: &str = "success on panel2: a chip in that tone under the pointer";
    const WARNING_HOVER: &str = "warning on panel2: a chip in that tone under the pointer";
    const ERROR_HOVER: &str = "error on panel2: a chip in that tone under the pointer";
    const DANGER: &str = "danger tone on panel: a danger button's words, icon and line at rest";
    const DANGER_RAISED: &str = "danger tone on panel2: a danger ghost on a raised box, a danger choice off under the pointer";
    const DANGER_GROUND: &str =
        "danger tone on ground: a danger ghost on the page, a danger choice off held down";
    const ON_DANGER: &str = "onplate on the danger fill: a danger button filled, on or under the pointer, an armed guard, a close key under the pointer";
    const ON_DANGER_LIT: &str = "onplate on the danger fill lit: a filled danger button or a danger choice on, under the pointer";
    const ON_DANGER_HELD: &str = "onplate on the danger fill held: a danger button held down";
    const THUMB: &str = "muted on panel: a message list's scrollbar thumb";
    const THUMB_HELD: &str = "ink on panel: the thumb under the pointer or held";

    /// The pairs saseon's parts draw, in the colours the draft gives them.
    fn pairs_drawn(theme: &Theme) -> [Pair; 33] {
        let pair = |what, fore, back, need| Pair {
            what,
            fore,
            back,
            need,
        };
        // The veil is drawn over a picture; over white it is at its lightest and its text at its least contrast.
        let veil = gpui::white().blend(Theme::VEIL);
        [
            pair(INK, theme.ink, theme.panel, Need::Text),
            pair(INK_HOVER, theme.ink, theme.panel2, Need::Text),
            pair(INK_PAGE, theme.ink, theme.ground, Need::Text),
            pair(MUTED, theme.muted, theme.panel, Need::Text),
            pair(ONPLATE, theme.onplate, theme.plate, Need::Text),
            pair(ONACCENT, theme.onaccent, theme.accent, Need::Text),
            pair(HAIR, theme.hair, theme.panel, Need::Graphic),
            pair(ACCENT, theme.accent, theme.panel, Need::Graphic),
            pair(RING, theme.ring, theme.panel, Need::Graphic),
            pair(RING_HOVER, theme.ring, theme.panel2, Need::Graphic),
            pair(
                FAINT_RINGS,
                theme.muted.opacity(FAINT_RING),
                theme.panel,
                Need::Graphic,
            ),
            pair(SIGNAL, theme.signal, theme.panel, Need::Text),
            pair(SIGNAL_HOVER, theme.signal, theme.panel2, Need::Text),
            pair(SUCCESS, theme.success, theme.panel, Need::Text),
            pair(WARNING, theme.warning, theme.panel, Need::Text),
            pair(ERROR, theme.error, theme.panel, Need::Text),
            pair(ON_SUCCESS, theme.onsuccess, theme.success, Need::Text),
            pair(ON_WARNING, theme.onwarning, theme.warning, Need::Text),
            pair(ON_ERROR, theme.onerror, theme.error, Need::Text),
            pair(SELECTION, theme.ink, theme.selection, Need::Text),
            pair(ON_VEIL, Theme::ON_VEIL, veil, Need::Text),
            pair(
                ONPLATE_HOVER,
                theme.onplate,
                theme.hover(theme.plate),
                Need::Text,
            ),
            pair(SUCCESS_HOVER, theme.success, theme.panel2, Need::Text),
            pair(WARNING_HOVER, theme.warning, theme.panel2, Need::Text),
            pair(ERROR_HOVER, theme.error, theme.panel2, Need::Text),
            pair(DANGER, theme.danger(Danger::Tone), theme.panel, Need::Text),
            pair(
                DANGER_RAISED,
                theme.danger(Danger::Tone),
                theme.panel2,
                Need::Text,
            ),
            pair(
                DANGER_GROUND,
                theme.danger(Danger::Tone),
                theme.ground,
                Need::Text,
            ),
            pair(
                ON_DANGER,
                theme.onplate,
                theme.danger(Danger::Fill),
                Need::Text,
            ),
            pair(
                ON_DANGER_LIT,
                theme.onplate,
                theme.danger(Danger::Lit),
                Need::Text,
            ),
            pair(
                ON_DANGER_HELD,
                theme.onplate,
                theme.danger(Danger::Held),
                Need::Text,
            ),
            pair(THUMB, theme.muted, theme.panel, Need::Graphic),
            pair(THUMB_HELD, theme.ink, theme.panel, Need::Graphic),
        ]
    }

    /// The pairs under what they need, by scheme and look, each with the issue that is to bring it up: none since #10.
    /// A pair that falls under its need fails the test, and so does one of these once it passes.
    const UNDER: [(&str, ThemeMode, &str); 0] = [];

    #[test]
    fn every_pair_the_parts_draw_has_the_contrast_it_needs_or_is_known_not_to() {
        for scheme in Scheme::ALL {
            for (look, look_name) in LOOKS {
                let pairs = pairs_drawn(&Theme::new(scheme, look));
                insta::assert_snapshot!(
                    format!("contrast_{}_{look_name}", scheme.name),
                    test::contrast_table(&pairs)
                );
                let under: BTreeSet<&str> = pairs
                    .iter()
                    .filter(|pair| !pair.passes())
                    .map(|pair| pair.what)
                    .collect();
                let known: BTreeSet<&str> = UNDER
                    .into_iter()
                    .filter(|(name, known_look, _)| *name == scheme.name && *known_look == look)
                    .map(|(_, _, what)| what)
                    .collect();
                assert_eq!(
                    under, known,
                    "{} {look_name}: the pairs under what they need",
                    scheme.name
                );
            }
        }
    }

    #[test]
    fn every_palette_runs_from_light_to_dark() {
        for scheme in Scheme::ALL {
            for (role, role_name) in ROLES {
                let shades = scheme.palette(role).shades;
                assert!(
                    shades.windows(2).all(|pair| pair[0].l > pair[1].l),
                    "{}: {role_name} darkens shade by shade",
                    scheme.name
                );
            }
        }
    }

    #[test]
    fn a_pair_takes_its_first_shade_in_light_and_its_second_in_dark() {
        let scheme = &Scheme::SILSEON;
        let pair = |look| Theme::new(scheme, look).pair(Role::Error, Shade::S600, Shade::S400);
        assert_eq!(
            pair(ThemeMode::Light),
            scheme.color(Role::Error, Shade::S600)
        );
        assert_eq!(
            pair(ThemeMode::Dark),
            scheme.color(Role::Error, Shade::S400)
        );
    }

    #[test]
    fn a_vibrant_appearance_is_the_look_it_is_vibrant_in() {
        assert_eq!(ThemeMode::from(WindowAppearance::Light), ThemeMode::Light);
        assert_eq!(
            ThemeMode::from(WindowAppearance::VibrantLight),
            ThemeMode::Light
        );
        assert_eq!(ThemeMode::from(WindowAppearance::Dark), ThemeMode::Dark);
        assert_eq!(
            ThemeMode::from(WindowAppearance::VibrantDark),
            ThemeMode::Dark
        );
    }

    #[gpui::test]
    fn the_theme_takes_the_windows_look_unless_one_is_held(cx: &mut gpui::TestAppContext) {
        let window = cx.add_empty_window();
        let theme = |window: &mut gpui::VisualTestContext| window.update(|_, cx| *cx.theme());
        // The test window's look is light.
        window
            .update(|window, cx| Theme::sync_system_appearance(&Scheme::SILSEON, None, window, cx));
        assert_eq!(
            theme(window),
            Theme::new(&Scheme::SILSEON, ThemeMode::Light)
        );
        window.update(|window, cx| {
            Theme::sync_system_appearance(&Scheme::SILSEON, Some(ThemeMode::Dark), window, cx);
        });
        assert_eq!(theme(window), Theme::new(&Scheme::SILSEON, ThemeMode::Dark));
    }

    #[gpui::test]
    fn a_held_look_is_kept_until_it_is_let_go(cx: &mut gpui::TestAppContext) {
        let window = cx.add_empty_window();
        let theme = |window: &mut gpui::VisualTestContext| window.update(|_, cx| *cx.theme());
        // The test window's look is light.
        window.update(|window, cx| {
            Theme::sync_system_appearance(&Scheme::GWANGSEON, None, window, cx);
        });
        window.update(|window, cx| Theme::change(Some(ThemeMode::Dark), window, cx));
        assert_eq!(
            theme(window),
            Theme::new(&Scheme::GWANGSEON, ThemeMode::Dark)
        );
        window.update(|window, cx| Theme::change(None, window, cx));
        assert_eq!(
            theme(window),
            Theme::new(&Scheme::GWANGSEON, ThemeMode::Light)
        );
    }

    #[gpui::test]
    fn the_window_is_followed_again_only_while_no_look_is_held(cx: &mut gpui::TestAppContext) {
        let window = cx.add_empty_window();
        let theme = |window: &mut gpui::VisualTestContext| window.update(|_, cx| *cx.theme());
        window.update(|window, cx| {
            Theme::sync_system_appearance(&Scheme::SASEON, Some(ThemeMode::Dark), window, cx);
        });
        // What the observer does when the system's look changes: GPUI 0.3.0 keeps the change it can simulate to itself.
        window.update(|window, cx| set_theme(&Scheme::SASEON, window, cx));
        assert_eq!(theme(window), Theme::new(&Scheme::SASEON, ThemeMode::Dark));
        window.update(|window, cx| Theme::change(None, window, cx));
        window.update(|window, cx| set_theme(&Scheme::SASEON, window, cx));
        assert_eq!(theme(window), Theme::new(&Scheme::SASEON, ThemeMode::Light));
    }

    const BASE_TEXT: &str = "foreground on background: the behaviour layer's text";
    const BASE_SURFACE: &str = "surface_foreground on surface: its text on a raised box";
    const BASE_QUIET: &str = "muted_foreground on background: its quieter text";
    const BASE_QUIET_FILL: &str = "muted_foreground on muted: its quieter text on a quieter fill";
    const BASE_LINK: &str = "primary on background: a link";
    const BASE_ON_PRIMARY: &str = "primary_foreground on primary: text on its primary fill";
    const BASE_ON_SECONDARY: &str = "secondary_foreground on secondary: text on its secondary fill";
    const BASE_ON_ACCENT: &str = "accent_foreground on accent: text on a control under the pointer";
    const BASE_ON_DESTRUCTIVE: &str =
        "destructive_foreground on destructive: text on the danger fill";
    const BASE_BORDER: &str = "border on background: its lines";
    const BASE_INPUT: &str = "input on background: the line of a field";
    const BASE_RING: &str = "ring on background: its focus ring";
    const BASE_RING_ON_FILL: &str =
        "ring on accent, secondary and muted (panel2): its focus ring round a quieter fill";
    const BASE_SELECTION: &str = "foreground on selection: chosen text";

    /// The pairs the behaviour layer can draw with the colours it is handed, and what each needs.
    fn base_pairs(colors: &gpui_base::ColorTokens) -> [Pair; 14] {
        let pair = |what, fore, back, need| Pair {
            what,
            fore,
            back,
            need,
        };
        [
            pair(BASE_TEXT, colors.foreground, colors.background, Need::Text),
            pair(
                BASE_SURFACE,
                colors.surface_foreground,
                colors.surface,
                Need::Text,
            ),
            pair(
                BASE_QUIET,
                colors.muted_foreground,
                colors.background,
                Need::Text,
            ),
            pair(
                BASE_QUIET_FILL,
                colors.muted_foreground,
                colors.muted,
                Need::Text,
            ),
            pair(BASE_LINK, colors.primary, colors.background, Need::Text),
            pair(
                BASE_ON_PRIMARY,
                colors.primary_foreground,
                colors.primary,
                Need::Text,
            ),
            pair(
                BASE_ON_SECONDARY,
                colors.secondary_foreground,
                colors.secondary,
                Need::Text,
            ),
            pair(
                BASE_ON_ACCENT,
                colors.accent_foreground,
                colors.accent,
                Need::Text,
            ),
            pair(
                BASE_ON_DESTRUCTIVE,
                colors.destructive_foreground,
                colors.destructive,
                Need::Text,
            ),
            pair(BASE_BORDER, colors.border, colors.background, Need::Graphic),
            pair(BASE_INPUT, colors.input, colors.background, Need::Graphic),
            pair(BASE_RING, colors.ring, colors.background, Need::Graphic),
            pair(BASE_RING_ON_FILL, colors.ring, colors.accent, Need::Graphic),
            pair(
                BASE_SELECTION,
                colors.foreground,
                colors.selection,
                Need::Text,
            ),
        ]
    }

    /// The behaviour layer's colours by the names it gives them, then the contrast of each pair it can draw.
    fn base_table(theme: &Theme) -> String {
        let colors = theme.base_colors();
        let named = [
            ("background", colors.background),
            ("foreground", colors.foreground),
            ("surface", colors.surface),
            ("surface_foreground", colors.surface_foreground),
            ("primary", colors.primary),
            ("primary_foreground", colors.primary_foreground),
            ("secondary", colors.secondary),
            ("secondary_foreground", colors.secondary_foreground),
            ("muted", colors.muted),
            ("muted_foreground", colors.muted_foreground),
            ("accent", colors.accent),
            ("accent_foreground", colors.accent_foreground),
            ("destructive", colors.destructive),
            ("destructive_foreground", colors.destructive_foreground),
            ("border", colors.border),
            ("input", colors.input),
            ("ring", colors.ring),
            ("selection", colors.selection),
        ];
        let appearance = match theme.base_appearance() {
            gpui_base::ThemeAppearance::Light => "light",
            gpui_base::ThemeAppearance::Dark => "dark",
        };
        let lines: Vec<String> = named
            .iter()
            .map(|(name, color)| format!("{name:<24}{}", test::hex(*color)))
            .collect();
        format!(
            "{} {appearance}\n{}\n\n{}",
            theme.scheme.name(),
            lines.join("\n"),
            test::contrast_table(&base_pairs(&colors))
        )
    }

    #[test]
    fn the_behaviour_layer_takes_every_scheme_and_look_with_the_contrast_it_needs() {
        for scheme in Scheme::ALL {
            for (look, look_name) in LOOKS {
                let theme = Theme::new(scheme, look);
                insta::assert_snapshot!(
                    format!("base_{}_{look_name}", scheme.name),
                    base_table(&theme)
                );
                let under: Vec<&str> = base_pairs(&theme.base_colors())
                    .iter()
                    .filter(|pair| !pair.passes())
                    .map(|pair| pair.what)
                    .collect();
                assert!(
                    under.is_empty(),
                    "{} {look_name}: the behaviour layer's pairs under what they need: {under:?}",
                    scheme.name
                );
                // One focus ring in a window, whichever layer draws it (#59).
                assert_eq!(
                    theme.base_colors().ring,
                    theme.ring,
                    "{} {look_name}: the behaviour layer's ring is saseon's",
                    scheme.name
                );
            }
        }
    }

    /// What the behaviour layer draws in now: its look and its colours.
    fn base_now(cx: &App) -> (gpui_base::ThemeAppearance, gpui_base::ColorTokens) {
        let base = gpui_base::Theme::global(cx);
        (base.appearance, base.tokens.colors)
    }

    /// What it draws in when it has `scheme` in `look`.
    fn base_in(
        scheme: &'static Scheme,
        look: ThemeMode,
    ) -> (gpui_base::ThemeAppearance, gpui_base::ColorTokens) {
        let theme = Theme::new(scheme, look);
        (theme.base_appearance(), theme.base_colors())
    }

    #[gpui::test]
    fn the_behaviour_layer_draws_in_each_theme_the_app_sets(cx: &mut gpui::TestAppContext) {
        // A theme set before `init` is handed over as it starts.
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Dark)));
        cx.update(crate::init);
        assert_eq!(
            cx.update(|cx| base_now(cx)),
            base_in(&Scheme::SASEON, ThemeMode::Dark)
        );
        let window = cx.add_empty_window();
        let now = |window: &mut gpui::VisualTestContext| {
            window.run_until_parked();
            window.update(|_, cx| base_now(cx))
        };
        // The test window's look is light.
        window
            .update(|window, cx| Theme::sync_system_appearance(&Scheme::SILSEON, None, window, cx));
        assert_eq!(now(window), base_in(&Scheme::SILSEON, ThemeMode::Light));
        window.update(|window, cx| Theme::change(Some(ThemeMode::Dark), window, cx));
        assert_eq!(now(window), base_in(&Scheme::SILSEON, ThemeMode::Dark));
        // An app, or its test, that sets a theme itself.
        window.update(|_, cx| cx.set_global(Theme::new(&Scheme::GWANGSEON, ThemeMode::Light)));
        assert_eq!(now(window), base_in(&Scheme::GWANGSEON, ThemeMode::Light));
    }

    #[test]
    fn the_plate_lightens_toward_the_panel_and_other_fills_darken_toward_the_ink() {
        let light = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        assert_eq!(
            light.hover(light.plate),
            light.plate.blend(light.panel.opacity(0.22))
        );
        assert_eq!(
            light.hover(light.accent),
            light.accent.blend(light.ink.opacity(0.18))
        );
        assert_ne!(light.hover(light.plate), light.plate);
    }
}
