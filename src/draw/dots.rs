//! Dots on a lattice at 45 degrees, and the field of faint ones nothing stands in.
//!
//! The lattice counts in half steps: a dot stands at `(a, b)` when `a + b` is even. Its half step is a whole number of
//! the screen's own pixels, so every dot falls on them the same way and none looks heavier than the next.
//!
//! The field is not an element for each dot, nor a path: it is one picture of a few steps, repeated, which GPUI keeps as
//! it keeps an icon. In an unoptimised build a field of 6,720 dots takes 0.1 ms that way and 36 ms as a path.

use std::cell::Cell;
use std::fmt::Write as _;
use std::rc::Rc;
use std::sync::LazyLock;

use gpui::{
    App, Bounds, ContentMask, Hsla, IntoElement, Pixels, Point, Styled as _, TransformationMatrix,
    Window, canvas, point, px, size,
};

use super::Dot;

/// A lattice of dots, in the pixels of a window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lattice {
    /// Where `(0, 0)` stands.
    zero: Point<f32>,
    /// Half a step.
    half: f32,
}

impl Lattice {
    /// The lattice whose half step is the most of the screen's pixels that go into `half`, one at least, with `(0, 0)` as
    /// near `zero` as they allow. `scale` is how many of them make a pixel of the window.
    pub(crate) fn new(zero: Point<Pixels>, half: f32, scale: f32) -> Self {
        // A hair over, so that a half step that is whole but for rounding stays what it is.
        let half = (half * scale + 1e-3).floor().max(1.);
        // Half a half step from a dot is an edge between two pixels, where the field's picture is put.
        let set_in = (half / 2.).fract();
        let whole = |at: Pixels| ((f32::from(at) * scale - set_in).round() + set_in) / scale;
        Self {
            zero: point(whole(zero.x), whole(zero.y)),
            half: half / scale,
        }
    }

    /// The lattice whose half step is `half` and whose `(0, 0)` stands at `zero`, both on whole pixels already.
    #[cfg(feature = "parts")]
    pub(crate) fn within(zero: Point<Pixels>, half: f32) -> Self {
        Self {
            zero: zero.map(f32::from),
            half,
        }
    }

    /// Half a step, in pixels of the window.
    pub(crate) const fn half(self) -> f32 {
        self.half
    }

    /// Where `(a, b)` stands.
    pub(crate) fn at(self, a: f32, b: f32) -> Point<Pixels> {
        point(
            px(self.zero.x + a * self.half),
            px(self.zero.y + b * self.half),
        )
    }

    /// The box from `(a, b)` to `(c, d)`.
    pub(crate) fn between(self, (a, b): (f32, f32), (c, d): (f32, f32)) -> Bounds<Pixels> {
        Bounds::from_corners(self.at(a, b), self.at(c, d))
    }
}

/// The dots of a lattice within a box, from its first column and row to its last.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Room {
    pub(crate) columns: (i16, i16),
    pub(crate) rows: (i16, i16),
}

impl Room {
    /// The dots of `lattice` that stand in `bounds` with `round` half steps more on every side.
    pub(crate) fn of(lattice: Lattice, bounds: Bounds<Pixels>, round: (f32, f32)) -> Self {
        let zero = lattice.at(0., 0.);
        let steps = |at: Pixels, zero: Pixels| f32::from(at - zero) / lattice.half();
        let span = |from: f32, to: f32, round: f32| {
            ((from - round).ceil() as i16, (to + round).floor() as i16)
        };
        Self {
            columns: span(
                steps(bounds.left(), zero.x),
                steps(bounds.right(), zero.x),
                round.0,
            ),
            rows: span(
                steps(bounds.top(), zero.y),
                steps(bounds.bottom(), zero.y),
                round.1,
            ),
        }
    }

    /// The box of those dots, half way to the ones round it.
    pub(crate) fn bounds(self, lattice: Lattice) -> Bounds<Pixels> {
        lattice.between(
            (
                f32::from(self.columns.0) - 0.5,
                f32::from(self.rows.0) - 0.5,
            ),
            (
                f32::from(self.columns.1) + 0.5,
                f32::from(self.rows.1) + 0.5,
            ),
        )
    }
}

/// How many half steps the field's picture is across and down: even, so the next one goes on where it ends.
const TILE: u8 = 16;

/// The field's picture, a unit to a half step, each dot half a unit in from the lines between units.
static FIELD: LazyLock<String> = LazyLock::new(|| {
    let mut picture =
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {TILE} {TILE}\">");
    let radius = Dot::Field.share() / 2.;
    for b in 0..TILE {
        for a in (b % 2..TILE).step_by(2) {
            let (x, y) = (f32::from(a) + 0.5, f32::from(b) + 0.5);
            write!(picture, "<circle cx=\"{x}\" cy=\"{y}\" r=\"{radius}\"/>")
                .expect("a string takes what is written to it");
        }
    }
    picture.push_str("</svg>");
    picture
});

/// Paints the field of `lattice` over `bounds` in `color`.
pub(crate) fn paint_field(
    lattice: Lattice,
    bounds: Bounds<Pixels>,
    color: Hsla,
    window: &mut Window,
    cx: &App,
) {
    let side = f32::from(TILE) * lattice.half;
    let corner = lattice.at(-0.5, -0.5);
    // How many pictures from the corner to the first that reaches into the box, and how many cover it from there.
    let covering = |from: Pixels, to: Pixels, corner: Pixels| {
        let steps = |at: Pixels| f32::from(at - corner) / side;
        let (first, last) = (steps(from).floor(), steps(to).ceil());
        (first, (last - first) as u16)
    };
    let (left, across) = covering(bounds.left(), bounds.right(), corner.x);
    let (top, down) = covering(bounds.top(), bounds.bottom(), corner.y);
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        for row in 0..down {
            for column in 0..across {
                let at = point(
                    corner.x + px((left + f32::from(column)) * side),
                    corner.y + px((top + f32::from(row)) * side),
                );
                let painted = window.paint_svg(
                    Bounds::new(at, size(px(side), px(side))),
                    "saseon/field-of-dots".into(),
                    Some(FIELD.as_bytes()),
                    TransformationMatrix::unit(),
                    color,
                    cx,
                );
                debug_assert!(
                    painted.is_ok(),
                    "the field's picture is an SVG: {painted:?}"
                );
            }
        }
    });
}

/// The field of dots nothing stands in, over the whole of its parent, which is `relative`: faint dots on a lattice at 45
/// degrees, `half` pixels to half a step or a little less, so that they fall on whole pixels of the screen. It says that
/// a place is empty; draw it in [`Theme::field`](crate::theme::Theme::field), and nothing to be read over it.
pub fn field(half: f32, color: Hsla) -> impl IntoElement {
    field_round(half, color, Hole::default())
}

/// Where what stands in a field is, known once it is laid out, which is before the field is painted.
pub(crate) type Hole = Rc<Cell<Option<Bounds<Pixels>>>>;

/// How far from what stands in a field its dots begin, in half steps.
const ROUND_HOLE: (f32, f32) = (2.9, 1.9);

/// [`field`] with no dots where `hole` says something stands, so that it can be read.
pub(crate) fn field_round(half: f32, color: Hsla, hole: Hole) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, cx: &mut App| {
            let lattice = Lattice::new(bounds.origin, half, window.scale_factor());
            let hole = hole
                .get()
                .map(|hole| Room::of(lattice, hole, ROUND_HOLE).bounds(lattice))
                .map(|hole| hole.intersect(&bounds))
                .filter(|hole| !hole.is_empty());
            let Some(hole) = hole else {
                paint_field(lattice, bounds, color, window, cx);
                return;
            };
            let (left, right) = (bounds.left(), bounds.right());
            let (top, bottom) = (bounds.top(), bounds.bottom());
            for (from, to) in [
                (point(left, top), point(right, hole.top())),
                (point(left, hole.top()), point(hole.left(), hole.bottom())),
                (point(hole.right(), hole.top()), point(right, hole.bottom())),
                (point(left, hole.bottom()), point(right, bottom)),
            ] {
                paint_field(lattice, Bounds::from_corners(from, to), color, window, cx);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dot_falls_on_the_screens_pixels_the_same_way() {
        for scale in [1., 1.25, 1.5, 2., 3.] {
            for asked in [0.2, 3., 4.87, 5.5, 6.09, 11.] {
                let lattice = Lattice::new(point(px(13.3), px(7.8)), asked, scale);
                let half = lattice.half() * scale;
                assert!(
                    (half - half.round()).abs() < 1e-3,
                    "{asked} at {scale}: {half}"
                );
                assert!(half >= 1. && (half <= asked * scale + 1e-2 || half <= 1.));
                let phase = |a: f32| (f32::from(lattice.at(a, 0.).x) * scale).rem_euclid(1.);
                let set_in = (half.round() / 2.).fract();
                for a in [0., 1., 2., 31.] {
                    let off = (phase(a) - set_in).abs();
                    assert!(
                        off.min(1. - off) < 1e-2,
                        "{asked} at {scale}: dot {a} is {off} off"
                    );
                }
            }
        }
    }

    #[test]
    fn the_fields_picture_goes_on_where_it_ends() {
        assert_eq!(
            FIELD.matches("<circle").count(),
            usize::from(TILE).pow(2) / 2
        );
        assert!(
            FIELD.contains("cx=\"0.5\" cy=\"0.5\"") && FIELD.contains("cx=\"15.5\" cy=\"15.5\"")
        );
        assert!(!FIELD.contains("cx=\"1.5\" cy=\"0.5\""));
    }
}
