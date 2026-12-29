//! The fill, its hatching and the keyboard ring follow one outline. Only a
//! component that explicitly supplies its own cut leaves the current family.

use gpui::{
    App, Bounds, Hsla, IntoElement, PathBuilder, Pixels, Point, RenderOnce, Window, point, px,
};

use super::{
    Border, Chamfer, Cut, RING_GAP, RING_WIDTH, cut, focus_ring_outline, outline, polygon,
    ring_outside, shaped_plate,
};
use crate::styles::{Corner, StyleSheet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Outline {
    Cut(Cut),
    Rounded(f32),
}

impl From<Corner> for Outline {
    fn from(corner: Corner) -> Self {
        match corner {
            Corner::Cut(step) => Self::Cut(cut(step)),
            Corner::Square => Self::Cut(Cut::default()),
            Corner::Rounded(radius) => Self::Rounded(radius.px()),
        }
    }
}

impl Outline {
    pub(crate) fn current(cx: &App, scale: Chamfer, filled: bool) -> Self {
        StyleSheet::current(cx).corner(scale, filled).into()
    }

    pub(crate) fn points(self, bounds: Bounds<Pixels>, inset: f32) -> Vec<Point<Pixels>> {
        match self {
            Self::Cut(cut) => outline(bounds, inset, cut),
            Self::Rounded(radius) => rounded(bounds, radius, inset),
        }
    }

    pub(crate) fn plate(self, fill: Option<Hsla>, border: Option<Border>) -> impl IntoElement {
        shaped_plate(self, fill, border)
    }

    pub(crate) fn focus(self, color: Hsla) -> impl IntoElement {
        ring_outside(color, move |bounds| {
            let points = match self {
                Self::Cut(cut) => focus_ring_outline(bounds, cut),
                Self::Rounded(radius) => rounded(bounds, radius, -(RING_GAP + RING_WIDTH / 2.)),
            };
            polygon(&points, PathBuilder::stroke(px(RING_WIDTH)))
        })
    }
}

/// Use the same convex polygon when clipping hatch lines as for the surface
/// and its edge. With eight segments per quarter a 16px radius is within 0.08px.
fn rounded(bounds: Bounds<Pixels>, radius: f32, inset: f32) -> Vec<Point<Pixels>> {
    let half = f32::from(bounds.size.width.min(bounds.size.height)) / 2.;
    let radius = radius.min(half);
    let inner = bounds.dilate(px(-radius));
    let radius = (radius - inset).max(0.);
    let mut points = Vec::with_capacity(36);
    for (quarter, center) in [
        (0., inner.bottom_right()),
        (1., inner.bottom_left()),
        (2., inner.origin),
        (3., inner.top_right()),
    ] {
        for step in 0..=8_u8 {
            let angle = (quarter + f32::from(step) / 8.) * std::f32::consts::FRAC_PI_2;
            let (sin, cos) = angle.sin_cos();
            points.push(center + point(px(radius * cos), px(radius * sin)));
        }
    }
    points
}

/// Resolve the edge inside the row's scope, including virtual rows which a
/// delegate may have built before the scope was entered.
#[derive(IntoElement)]
pub(super) struct Choice {
    pub(super) chamfer: Chamfer,
    pub(super) fill: Hsla,
}

impl RenderOnce for Choice {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        Outline::current(cx, self.chamfer, true).plate(Some(self.fill), None)
    }
}
