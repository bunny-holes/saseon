//! The palettes saseon's schemes are made of, for an app's own [`Scheme`](crate::theme::Scheme) to take: a signal, greys and
//! statuses, each eleven OKLCH shades with the colour text takes on them, as `web/themes/` writes them.

use crate::theme::color::oklch;
use crate::theme::scheme::{Palette, Shade};

/// A burnt orange, light text from 600 on.
pub const ORANGE: Palette = Palette::new(
    [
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
    oklch(0.17, 0.03, 40.),
    oklch(0.97, 0.02, 50.),
    Shade::S600,
);

/// saseon's signal: apricot, dark text up to 500.
pub const APRICOT: Palette = Palette::new(
    [
        oklch(0.977, 0.019, 75.),
        oklch(0.947, 0.042, 74.),
        oklch(0.898, 0.075, 69.),
        oklch(0.848, 0.109, 69.),
        oklch(0.812, 0.127, 67.),
        oklch(0.781, 0.14, 64.),
        oklch(0.598, 0.132, 59.),
        oklch(0.479, 0.112, 60.),
        oklch(0.405, 0.092, 61.),
        oklch(0.326, 0.069, 62.),
        oklch(0.234, 0.044, 65.),
    ],
    oklch(0.18, 0.02, 60.),
    oklch(0.977, 0.019, 75.),
    Shade::S600,
);

/// jikseon's signal: a clear orange, dark text up to 500.
pub const TANGERINE: Palette = Palette::new(
    [
        oklch(0.975, 0.02, 55.),
        oklch(0.945, 0.045, 52.),
        oklch(0.895, 0.085, 48.),
        oklch(0.83, 0.125, 45.),
        oklch(0.765, 0.165, 43.),
        oklch(0.705, 0.2, 40.),
        oklch(0.6, 0.185, 38.),
        oklch(0.52, 0.16, 37.),
        oklch(0.44, 0.13, 36.),
        oklch(0.36, 0.1, 35.),
        oklch(0.24, 0.06, 34.),
    ],
    oklch(0.18, 0.02, 40.),
    oklch(0.975, 0.02, 55.),
    Shade::S600,
);

/// gokseon's signal: coral, dark text up to 500.
pub const CORAL: Palette = Palette::new(
    [
        oklch(0.975, 0.015, 15.),
        oklch(0.945, 0.035, 14.),
        oklch(0.89, 0.075, 13.),
        oklch(0.82, 0.12, 14.),
        oklch(0.75, 0.165, 15.),
        oklch(0.7, 0.195, 17.),
        oklch(0.585, 0.2, 19.),
        oklch(0.5, 0.175, 20.),
        oklch(0.42, 0.145, 20.),
        oklch(0.345, 0.11, 20.),
        oklch(0.24, 0.07, 20.),
    ],
    oklch(0.18, 0.02, 20.),
    oklch(0.975, 0.015, 15.),
    Shade::S600,
);

/// neungseon's signal: a fresh green, dark text up to 500.
pub const JADE: Palette = Palette::new(
    [
        oklch(0.98, 0.02, 165.),
        oklch(0.95, 0.05, 163.),
        oklch(0.905, 0.09, 162.),
        oklch(0.86, 0.12, 161.),
        oklch(0.815, 0.14, 160.),
        oklch(0.765, 0.15, 159.),
        oklch(0.56, 0.125, 158.),
        oklch(0.47, 0.105, 157.),
        oklch(0.4, 0.085, 157.),
        oklch(0.33, 0.065, 158.),
        oklch(0.23, 0.045, 160.),
    ],
    oklch(0.18, 0.02, 160.),
    oklch(0.98, 0.02, 165.),
    Shade::S600,
);

/// saseon's surface: white panels on warm paper, with a warm ink.
pub const PAPER: Palette = Palette::new(
    [
        oklch(1., 0., 0.),
        oklch(0.957, 0.009, 78.),
        oklch(0.932, 0.009, 78.),
        oklch(0.878, 0.014, 78.),
        oklch(0.725, 0.014, 71.),
        oklch(0.63, 0.014, 71.),
        oklch(0.51, 0.013, 72.),
        oklch(0.391, 0.013, 67.),
        oklch(0.289, 0.009, 53.),
        oklch(0.229, 0.006, 56.),
        oklch(0.18, 0.004, 48.),
    ],
    oklch(0.18, 0.004, 48.),
    oklch(1., 0., 0.),
    Shade::S500,
);

/// Warm greys in the light shades, cool in the dark.
pub const WARM_GREY: Palette = Palette::new(
    [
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
    oklch(0.16, 0.004, 286.),
    oklch(0.97, 0.003, 106.),
    Shade::S500,
);

/// A green for what went well.
pub const GREEN: Palette = Palette::new(
    [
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
    oklch(0.27, 0.063, 153.),
    oklch(0.98, 0.018, 156.),
    Shade::S700,
);

/// A yellow for what asks for a look.
pub const YELLOW: Palette = Palette::new(
    [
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
    oklch(0.29, 0.064, 54.),
    oklch(0.99, 0.026, 102.),
    Shade::S700,
);

/// A red for what failed.
pub const RED: Palette = Palette::new(
    [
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
    oklch(0.26, 0.089, 26.),
    oklch(0.97, 0.013, 17.),
    Shade::S600,
);

/// silseon's signal: blue, with the ink as its dark text.
pub const BLUE: Palette = Palette::new(
    [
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
    oklch(0.18, 0.004, 264.),
    oklch(0.97, 0.014, 255.),
    Shade::S600,
);

/// silseon's surface: cool greys.
pub const COOL_GREY: Palette = Palette::new(
    [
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
    oklch(0.18, 0.004, 264.),
    oklch(0.97, 0.003, 286.),
    Shade::S600,
);

/// An emerald for what went well.
pub const EMERALD: Palette = Palette::new(
    [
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
    oklch(0.26, 0.049, 173.),
    oklch(0.98, 0.021, 166.),
    Shade::S700,
);

/// An amber for what asks for a look.
pub const AMBER: Palette = Palette::new(
    [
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
    oklch(0.28, 0.074, 46.),
    oklch(0.99, 0.016, 95.),
    Shade::S700,
);

/// gwangseon's signal: a bright amber at 400 for the dark look, deeper from 500 on for the light, with the ink as its dark text.
pub const BRIGHT_AMBER: Palette = Palette::new(
    [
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
    oklch(0.15, 0.002, 286.),
    oklch(0.97, 0.021, 72.),
    Shade::S700,
);

/// A pale ice blue, gwangseon's second signal.
pub const ICE: Palette = Palette::new(
    [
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
    oklch(0.27, 0.051, 236.),
    oklch(0.97, 0.014, 236.),
    Shade::S700,
);

/// A pale mint, gwangseon's third signal.
pub const MINT: Palette = Palette::new(
    [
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
    oklch(0.27, 0.039, 183.),
    oklch(0.97, 0.01, 183.),
    Shade::S700,
);

/// A pale leaf green for what went well.
pub const LEAF: Palette = Palette::new(
    [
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
    oklch(0.27, 0.068, 130.),
    oklch(0.97, 0.018, 130.),
    Shade::S700,
);

/// A pale sand for what asks for a look.
pub const SAND: Palette = Palette::new(
    [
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
    oklch(0.27, 0.052, 75.),
    oklch(0.97, 0.014, 75.),
    Shade::S700,
);

/// A pale rose for what failed.
pub const ROSE: Palette = Palette::new(
    [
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
    oklch(0.27, 0.078, 10.),
    oklch(0.97, 0.015, 10.),
    Shade::S600,
);

/// gwangseon's surface: paper in the light shades, ink in the dark.
pub const INK_PAPER: Palette = Palette::new(
    [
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
    oklch(0.15, 0.002, 286.),
    oklch(0.98, 0.002, 107.),
    Shade::S500,
);
