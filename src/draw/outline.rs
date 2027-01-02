//! The box under a part: its fill, its line, its shadow and the ring of the keyboard, all with one corner.
//! GPUI paints every one of them as a quad, so none needs a path or a canvas.

use gpui::{Div, Hsla, InteractiveElement as _, Pixels, Styled as _, div, px};

use super::{Border, Lift, RING_GAP, RING_WIDTH, Radius, Stroke, shadows};

/// How round the corners of a box are, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Outline(pub(crate) f32);

impl Outline {
    pub(crate) const SQUARE: Self = Self(0.);

    pub(crate) const fn of(radius: Radius) -> Self {
        Self(radius.px())
    }

    /// The corner of what lies `by` inside of this one.
    pub(crate) fn inside(self, by: f32) -> Self {
        Self((self.0 - by).max(0.))
    }

    pub(crate) const fn radius(self) -> Pixels {
        px(self.0)
    }

    /// A layer over the whole of a `relative` box.
    fn layer(self) -> Div {
        div().absolute().inset_0().rounded(self.radius())
    }

    pub(crate) fn plate(self, fill: Option<Hsla>, border: Option<Border>) -> Div {
        let plate = self.layer();
        let plate = match fill {
            Some(fill) => plate.bg(fill),
            None => plate,
        };
        match border {
            None => plate,
            Some(Border::Solid(color)) => plate.border_1().border_color(color),
            Some(Border::Dashed(color)) => plate.border_1().border_dashed().border_color(color),
        }
    }

    /// What the box casts. It goes under the plate, which covers what falls inside of the box.
    pub(crate) fn shadow(self, lift: Lift, color: Hsla) -> Div {
        self.layer().shadow(shadows(lift, color))
    }

    /// The ring round what has the keyboard.
    pub(crate) fn focus(self, color: Hsla) -> Div {
        let reach = RING_GAP + RING_WIDTH;
        let corner = if self.0 > 0. { self.0 + reach } else { 0. };
        div()
            .debug_selector(|| "focus-ring".to_owned())
            .absolute()
            .inset(px(-reach))
            .rounded(px(corner))
            .border(px(Stroke::Line.px()))
            .border_color(color)
    }
}
