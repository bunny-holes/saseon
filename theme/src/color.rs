//! The one colour type the numbers are written in: OKLCH, as the web writes it.

/// A colour as the web writes it, `oklch(l c h)`: lightness from 0 to 1, chroma, and hue in degrees. Every colour of a
/// [`Scheme`](crate::Scheme) is one, so the numbers here and in `web/themes/` are the same.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Oklch {
    l: f32,
    c: f32,
    h: f32,
}

/// `oklch(l c h)`: the colour of lightness `l` (0 to 1), chroma `c` and hue `h` in degrees.
pub const fn oklch(l: f32, c: f32, h: f32) -> Oklch {
    Oklch { l, c, h }
}

impl Oklch {
    /// The colour of lightness `l` (0 to 1), chroma `c` and hue `h` in degrees: [`oklch`].
    pub const fn new(l: f32, c: f32, h: f32) -> Self {
        oklch(l, c, h)
    }

    /// The lightness, from 0 to 1.
    pub const fn lightness(self) -> f32 {
        self.l
    }

    /// The chroma.
    pub const fn chroma(self) -> f32 {
        self.c
    }

    /// The hue in degrees.
    pub const fn hue(self) -> f32 {
        self.h
    }

    /// The colour in sRGB, red, green and blue from 0 to 1, the way a browser draws it on an sRGB screen: through Oklab
    /// to linear light, each channel clipped to what sRGB holds.
    pub fn to_srgb(self) -> [f32; 3] {
        let (sin, cos) = f64::from(self.h).to_radians().sin_cos();
        let lightness = f64::from(self.l);
        let (a, b) = (f64::from(self.c) * cos, f64::from(self.c) * sin);
        let long = (lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let middle = (lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let short = (lightness - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
        [
            encode(4.076_741_662_1 * long - 3.307_711_591_3 * middle + 0.230_969_929_2 * short),
            encode(-1.268_438_004_6 * long + 2.609_757_401_1 * middle - 0.341_319_396_5 * short),
            encode(-0.004_196_086_3 * long - 0.703_418_614_7 * middle + 1.707_614_701 * short),
        ]
    }

    /// The colour as `#rrggbb`, each channel of [`Self::to_srgb`] rounded to the nearest of its 256 steps.
    pub fn to_hex(self) -> String {
        let [r, g, b] = self
            .to_srgb()
            .map(|channel| (channel.clamp(0., 1.) * 255.).round() as u8);
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    /// The colour as GPUI draws it: [`Self::to_srgb`], opaque.
    #[cfg(feature = "gpui")]
    pub fn to_hsla(self) -> gpui::Hsla {
        let [r, g, b] = self.to_srgb();
        gpui::Rgba { r, g, b, a: 1. }.into()
    }
}

#[cfg(feature = "gpui")]
impl From<Oklch> for gpui::Hsla {
    fn from(color: Oklch) -> Self {
        color.to_hsla()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_and_black_are_white_and_black() {
        assert_eq!(oklch(1., 0., 0.).to_hex(), "#ffffff");
        assert_eq!(oklch(0., 0., 0.).to_hex(), "#000000");
    }

    #[test]
    fn a_colour_out_of_srgb_is_clipped() {
        let [r, g, b] = oklch(0.7, 0.4, 30.).to_srgb();
        for channel in [r, g, b] {
            assert!((0. ..=1.).contains(&channel));
        }
    }
}
