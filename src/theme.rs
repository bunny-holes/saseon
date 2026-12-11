//! The colours of saseon's line language, in [Skeleton](https://www.skeleton.dev)'s colour system as it is. A [`Scheme`]
//! is Skeleton's theme: for each of seven roles a palette of eleven OKLCH shades, and the colour text takes on each.
//! `web/themes/` writes the same numbers for the web, and a test here fails when the two differ. A [`Theme`] is what
//! the parts draw with: tokens paired out of one scheme for light or for dark, the way `web/line.css` pairs them, so
//! light and dark are two looks of one scheme, not two schemes. The only file that makes colours.

use gpui::{App, Global, Hsla, Rgba, Window, WindowAppearance};

/// Light or dark: which shade of each pair a token takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// Dark ink on light panels.
    Light,
    /// Light ink on dark panels.
    Dark,
}

impl From<WindowAppearance> for Look {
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
        oklch(0.67, 0.19, 41.),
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
        oklch(0.51, 0.008, 286.),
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
    pub look: Look,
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
    /// A thin line that divides or edges a box.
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

    /// The tokens of `scheme` in `look`, paired the way `web/line.css` pairs them: each takes its first shade in light
    /// and its second in dark.
    pub fn new(scheme: &'static Scheme, look: Look) -> Self {
        let pick = |light, dark| match look {
            Look::Light => light,
            Look::Dark => dark,
        };
        let surface = |light, dark| scheme.color(Role::Surface, pick(light, dark));
        let primary = |light, dark| scheme.color(Role::Primary, pick(light, dark));
        let on_primary = |light, dark| scheme.contrast(Role::Primary, pick(light, dark));
        Self {
            scheme,
            look,
            ground: surface(Shade::S200, Shade::S950),
            panel: surface(Shade::S50, Shade::S900),
            panel2: surface(Shade::S100, Shade::S800),
            ink: surface(Shade::S950, Shade::S50),
            muted: surface(Shade::S600, Shade::S400),
            hair: surface(Shade::S400, Shade::S600),
            faint: surface(Shade::S300, Shade::S800),
            accent: primary(Shade::S500, Shade::S400),
            plate: surface(Shade::S950, Shade::S50),
            onplate: surface(Shade::S50, Shade::S950),
            onaccent: on_primary(Shade::S500, Shade::S400),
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
            match self.look {
                Look::Light => light,
                Look::Dark => dark,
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

/// The look the app holds whatever the system's, set by `follow_look` and `hold_look`; `None` follows the system.
struct Held(Option<Look>);

impl Global for Held {}

/// Sets `scheme`'s theme for the look held, or for the window's when none is.
fn set_theme(scheme: &'static Scheme, window: &Window, cx: &mut App) {
    let look = cx
        .global::<Held>()
        .0
        .unwrap_or_else(|| window.appearance().into());
    cx.set_global(Theme::new(scheme, look));
}

/// Sets `scheme`'s theme for the window's look now, and again each time the system's look changes, drawing the window
/// again. `hold` is the look the app holds whatever the system's, `None` to follow the system; `hold_look` changes it
/// later.
pub fn follow_look(scheme: &'static Scheme, hold: Option<Look>, window: &mut Window, cx: &mut App) {
    cx.set_global(Held(hold));
    set_theme(scheme, window, cx);
    window
        .observe_window_appearance(move |window, cx| {
            set_theme(scheme, window, cx);
            window.refresh();
        })
        .detach();
}

/// Holds `look` whatever the system's, or with `None` lets go so the theme follows the window's look again, and draws
/// every window again. It keeps the scheme `follow_look` set, for an app that lets its people choose light, dark or the
/// system's look while it runs.
///
/// # Panics
///
/// Before `follow_look` has set a theme.
pub fn hold_look(look: Option<Look>, window: &mut Window, cx: &mut App) {
    let scheme = cx.global::<Theme>().scheme;
    cx.set_global(Held(look));
    set_theme(scheme, window, cx);
    cx.refresh_windows();
}

/// The font of names and titles.
pub const DISPLAY: &str = "Chakra Petch";

/// The font of the words a control says: option titles.
pub const SANS: &str = "Inter Tight";

/// The font of the small upper-case lines under a name.
pub const MONO: &str = "JetBrains Mono";

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const ROLES: [(Role, &str); 7] = [
        (Role::Primary, "primary"),
        (Role::Secondary, "secondary"),
        (Role::Tertiary, "tertiary"),
        (Role::Success, "success"),
        (Role::Warning, "warning"),
        (Role::Error, "error"),
        (Role::Surface, "surface"),
    ];

    const SHADES: [(Shade, u16); 11] = [
        (Shade::S50, 50),
        (Shade::S100, 100),
        (Shade::S200, 200),
        (Shade::S300, 300),
        (Shade::S400, 400),
        (Shade::S500, 500),
        (Shade::S600, 600),
        (Shade::S700, 700),
        (Shade::S800, 800),
        (Shade::S900, 900),
        (Shade::S950, 950),
    ];

    /// Each scheme's web side, as `web/themes/` writes it.
    const WEB: [(&Scheme, &str); 3] = [
        (&Scheme::SASEON, include_str!("../web/themes/saseon.css")),
        (&Scheme::SILSEON, include_str!("../web/themes/silseon.css")),
        (
            &Scheme::GWANGSEON,
            include_str!("../web/themes/gwangseon.css"),
        ),
    ];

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

    /// The colour a screen shows for `color`, as `0xRRGGBB`.
    fn hex(color: Hsla) -> u32 {
        let Rgba { r, g, b, .. } = color.to_rgb();
        [r, g, b]
            .into_iter()
            .fold(0, |hex, channel| hex << 8 | (channel * 255.).round() as u32)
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
            .map(hex)
        };
        assert_eq!(
            tokens(Theme::new(&Scheme::SASEON, Look::Light)),
            [
                0xd4d4d2, 0xf5f5f3, 0xebebe9, 0x0d0d0f, 0x65656b, 0xa1a1a1, 0xc7c7c5, 0xf16222,
                0x0d0d0f, 0xf5f5f3, 0x1a0b06,
            ]
        );
        assert_eq!(
            tokens(Theme::new(&Scheme::SASEON, Look::Dark)),
            [
                0x0d0d0f, 0x1a1a1e, 0x26262a, 0xf5f5f3, 0xa1a1a1, 0x65656b, 0x26262a, 0xfd7f44,
                0xf5f5f3, 0x0d0d0f, 0x1a0b06,
            ]
        );
    }

    /// WCAG's contrast ratio of two colours.
    fn contrast(one: Hsla, other: Hsla) -> f32 {
        let luminance = |color: Hsla| {
            let Rgba { r, g, b, .. } = color.to_rgb();
            let linear = |channel: f32| {
                if channel <= 0.040_45 {
                    channel / 12.92
                } else {
                    ((channel + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
        };
        let (one, other) = (luminance(one), luminance(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    #[test]
    fn text_reads_on_what_it_sits_on_in_every_scheme_and_look() {
        for scheme in Scheme::ALL {
            for look in [Look::Light, Look::Dark] {
                let theme = Theme::new(scheme, look);
                let at = format!("{} {look:?}", scheme.name);
                assert!(
                    contrast(theme.ink, theme.panel) >= 7.,
                    "{at}: ink on the panel"
                );
                assert!(
                    contrast(theme.onplate, theme.plate) >= 7.,
                    "{at}: text on the plate"
                );
                assert!(
                    contrast(theme.muted, theme.panel) >= 4.5,
                    "{at}: muted text on the panel"
                );
                assert!(
                    contrast(theme.onaccent, theme.accent) >= 4.5,
                    "{at}: text on the accent"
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
        assert_eq!(pair(Look::Light), scheme.color(Role::Error, Shade::S600));
        assert_eq!(pair(Look::Dark), scheme.color(Role::Error, Shade::S400));
    }

    #[test]
    fn a_vibrant_appearance_is_the_look_it_is_vibrant_in() {
        assert_eq!(Look::from(WindowAppearance::Light), Look::Light);
        assert_eq!(Look::from(WindowAppearance::VibrantLight), Look::Light);
        assert_eq!(Look::from(WindowAppearance::Dark), Look::Dark);
        assert_eq!(Look::from(WindowAppearance::VibrantDark), Look::Dark);
    }

    #[gpui::test]
    fn the_theme_takes_the_windows_look_unless_one_is_held(cx: &mut gpui::TestAppContext) {
        let window = cx.add_empty_window();
        let theme =
            |window: &mut gpui::VisualTestContext| window.update(|_, cx| *cx.global::<Theme>());
        // The test window's look is light.
        window.update(|window, cx| follow_look(&Scheme::SILSEON, None, window, cx));
        assert_eq!(theme(window), Theme::new(&Scheme::SILSEON, Look::Light));
        window.update(|window, cx| follow_look(&Scheme::SILSEON, Some(Look::Dark), window, cx));
        assert_eq!(theme(window), Theme::new(&Scheme::SILSEON, Look::Dark));
    }

    #[gpui::test]
    fn a_held_look_is_kept_until_it_is_let_go(cx: &mut gpui::TestAppContext) {
        let window = cx.add_empty_window();
        let theme =
            |window: &mut gpui::VisualTestContext| window.update(|_, cx| *cx.global::<Theme>());
        // The test window's look is light.
        window.update(|window, cx| follow_look(&Scheme::GWANGSEON, None, window, cx));
        window.update(|window, cx| hold_look(Some(Look::Dark), window, cx));
        assert_eq!(theme(window), Theme::new(&Scheme::GWANGSEON, Look::Dark));
        window.update(|window, cx| hold_look(None, window, cx));
        assert_eq!(theme(window), Theme::new(&Scheme::GWANGSEON, Look::Light));
    }

    #[gpui::test]
    fn the_window_is_followed_again_only_while_no_look_is_held(cx: &mut gpui::TestAppContext) {
        let window = cx.add_empty_window();
        let theme =
            |window: &mut gpui::VisualTestContext| window.update(|_, cx| *cx.global::<Theme>());
        window.update(|window, cx| follow_look(&Scheme::SASEON, Some(Look::Dark), window, cx));
        // What the observer does when the system's look changes: GPUI 0.3.0 keeps the change it can simulate to itself.
        window.update(|window, cx| set_theme(&Scheme::SASEON, window, cx));
        assert_eq!(theme(window), Theme::new(&Scheme::SASEON, Look::Dark));
        window.update(|window, cx| hold_look(None, window, cx));
        window.update(|window, cx| set_theme(&Scheme::SASEON, window, cx));
        assert_eq!(theme(window), Theme::new(&Scheme::SASEON, Look::Light));
    }

    #[test]
    fn the_plate_lightens_toward_the_panel_and_other_fills_darken_toward_the_ink() {
        let light = Theme::new(&Scheme::SASEON, Look::Light);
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
