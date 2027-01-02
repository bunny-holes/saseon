//! What a part is drawn with: boxes, which GPUI paints as quads, and hatching, rings and dots, which are paths in a
//! canvas that fills its parent.

use gpui::{
    Animation, AnimationExt as _, App, Bounds, BoxShadow, FocusHandle, Hsla, InteractiveElement,
    IntoElement, ParentElement, PathBuilder, Pixels, Point, RenderOnce, Styled,
    Window, canvas, div, point, px,
};

use crate::motion::{Pace, ease_out};

/// The steps of form, from [`crate::theme`]: how round a corner is ([`Radius`]), how far a shadow falls ([`Lift`]), how
/// thick a line is ([`Stroke`]), how close hatching stands ([`Hatch`]), how large a dot is ([`Dot`]) and how much of itself
/// a thing that is not now keeps ([`Fade`]).
pub use crate::theme::{Dot, Fade, Hatch, Lift, Radius, Stroke};

mod control;
mod dots;
mod outline;
pub(crate) use control::{ControlFace, Made};
pub(crate) use outline::Outline;

pub use dots::field;
#[cfg(feature = "parts")]
pub(crate) use dots::{Hole, Lattice, Room, field_round, paint_field};

/// A closed path through `corners`, built with `builder`: a fill or a stroke. `None` when there are no corners.
pub fn polygon(corners: &[Point<Pixels>], mut builder: PathBuilder) -> Option<gpui::Path> {
    if corners.is_empty() {
        return None;
    }
    trace(corners, &mut builder);
    builder.build().ok()
}

/// Goes round `corners` once with `builder`. Nothing when there are none.
fn trace(corners: &[Point<Pixels>], builder: &mut PathBuilder) {
    let Some((first, rest)) = corners.split_first() else {
        return;
    };
    builder.move_to(*first);
    for corner in rest {
        builder.line_to(*corner);
    }
    builder.close();
}

/// The line round what is chosen where it stands free, on a board or a canvas: 4px outside of its parent, which is
/// `relative`. Draw it in the accent. In a list or a bar what is chosen is the plate.
pub fn brackets(color: Hsla) -> impl IntoElement {
    div()
        .absolute()
        .inset(px(-4.))
        .rounded(px(Radius::Row.px() + 4.))
        .border_2()
        .border_color(color)
}

/// The gap between an element and its focus ring, and the ring's line width, as in the draft's `:focus-visible`.
const RING_GAP: f32 = 3.;
const RING_WIDTH: f32 = Stroke::Line.px();
/// Whether a ring shows on `handle`: where the keyboard has taken the focus, not where a press has. This is the draft's
/// `:focus-visible`.
pub fn focus_visible(handle: &FocusHandle, window: &Window) -> bool {
    handle.is_focused(window) && window.last_input_was_keyboard()
}

/// A ring outside the element it is a child of, as round as the element is. Draw it in
/// [`crate::theme::Theme::ring`], the one colour of the focus ring. The parent must be `relative`.
pub fn focus_ring(radius: impl Into<Pixels>, color: Hsla) -> impl IntoElement {
    Outline(f32::from(radius.into())).focus(color)
}

/// [`focus_ring`] round a round element.
pub(crate) fn focus_circle(color: Hsla) -> impl IntoElement {
    let reach = RING_GAP + RING_WIDTH;
    div()
        .absolute()
        .inset(px(-reach))
        .rounded_full()
        .border(px(RING_WIDTH))
        .border_color(color)
}

/// How a plate's 1px border is drawn.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum Border {
    /// An unbroken line.
    Solid(Hsla),
    /// The draft's `border-dashed`.
    Dashed(Hsla),
}

/// A box behind what stands on it: a fill, then a 1px border. Use it as the first child of a relative box.
pub fn plate(
    radius: impl Into<Pixels>,
    fill: Option<Hsla>,
    border: Option<Hsla>,
) -> impl IntoElement {
    edged_plate(radius, fill, border.map(Border::Solid))
}

/// The plate under a row that is chosen: the row's first child, which is `relative`. It goes `foot` below the inside of
/// the row, over the line there.
pub(crate) fn chosen_plate(radius: Radius, foot: f32, fill: Hsla) -> gpui::Div {
    Outline::of(radius).plate(Some(fill), None).bottom(px(-foot))
}

/// The hover of a row is as round as its plate.
pub(crate) const ROW_HOVER: &str = "saseon-row-hover";

pub(crate) fn hover_plate(radius: Radius, fill: Hsla) -> impl IntoElement {
    chosen_plate(radius, 0., fill)
        .invisible()
        .group_hover(ROW_HOVER, gpui::StyleRefinement::visible)
}

/// A plate whose border may be dashed.
pub fn edged_plate(
    radius: impl Into<Pixels>,
    fill: Option<Hsla>,
    border: Option<Border>,
) -> impl IntoElement {
    Outline(f32::from(radius.into())).plate(fill, border)
}

/// What a box that floats casts on what is under it. Use it as a child of a relative box, before the [`plate`] it is cast
/// by. `color` is [`Theme::shadow`](crate::theme::Theme::shadow), and on a veil
/// [`Theme::deep_shadow`](crate::theme::Theme::deep_shadow).
///
/// ```
/// use saseon::{IntoElement, ParentElement as _, Styled as _, div};
/// use saseon::draw::{Lift, Radius, plate, shadow};
/// use saseon::theme::Theme;
///
/// # fn view(theme: &Theme) -> impl IntoElement {
/// div()
///     .relative()
///     .child(shadow(Radius::Row, Lift::Float, theme.shadow()))
///     .child(plate(Radius::Row, Some(theme.panel()), Some(theme.hair())))
/// # }
/// ```
pub fn shadow(radius: impl Into<Pixels>, lift: Lift, color: Hsla) -> impl IntoElement {
    Outline(f32::from(radius.into())).shadow(lift, color)
}

/// [`shadow`] as a style takes it: a wide one below the box, and a close one that parts it from what it stands on.
pub(crate) fn shadows(lift: Lift, color: Hsla) -> Vec<BoxShadow> {
    let cast = |share: f32, down: f32, blur: f32| BoxShadow {
        color: color.opacity(share),
        offset: point(px(0.), px(down)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    };
    vec![
        cast(0.7, lift.px() * 0.8, lift.px() * 2.4),
        cast(0.4, 1., 3.),
    ]
}

/// Which corner of a box something stands in.
#[derive(Clone, Copy)]
pub enum Corner {
    /// The top left corner.
    TopLeft,
    /// The top right corner.
    TopRight,
    /// The bottom right corner.
    BottomRight,
    /// The bottom left corner.
    BottomLeft,
}

type Xy = (f32, f32);

/// The part of a convex polygon that keeps `side(point) >= 0` (Sutherland-Hodgman, one edge of the clip).
fn clip_to_side(polygon: &[Xy], side: impl Fn(Xy) -> f32) -> Vec<Xy> {
    let mut kept = Vec::with_capacity(polygon.len() + 1);
    for (index, &from) in polygon.iter().enumerate() {
        let to = polygon[(index + 1) % polygon.len()];
        let (d_from, d_to) = (side(from), side(to));
        if d_from >= 0. {
            kept.push(from);
        }
        if (d_from >= 0.) != (d_to >= 0.) {
            // Rounding the ratio to f32 first can put an intersection just
            // outside the edge, even when the edge is horizontal.
            let t = f64::from(d_from) / (f64::from(d_from) - f64::from(d_to));
            let lerp = |a: f32, b: f32| (f64::from(a) + t * (f64::from(b) - f64::from(a))) as f32;
            kept.push((lerp(from.0, to.0), lerp(from.1, to.1)));
        }
    }
    kept
}

/// The part of a convex polygon between the lines `x + y = low` and `x + y = high`. Empty when none is.
fn clip_to_band(polygon: &[Xy], low: f32, high: f32) -> Vec<Xy> {
    let above = clip_to_side(polygon, |(x, y)| x + y - low);
    if above.is_empty() {
        return above;
    }
    clip_to_side(&above, |(x, y)| high - (x + y))
}

/// Paints the hatch lines of `line` across a box, each `thickness` thick across the line, counted from its top left.
fn paint_hatch_lines(window: &mut Window, bounds: Bounds<Pixels>, line: Hsla, thickness: f32) {
    let (left, top) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let local: [Xy; 4] = [(0., 0.), (width, 0.), (width, height), (0., height)];
    // A line's thickness is measured across it, which is root 2 shorter than along `x + y`.
    let (step, thickness) = (
        Hatch::PERIOD * std::f32::consts::SQRT_2,
        thickness * std::f32::consts::SQRT_2,
    );
    let mut lines = PathBuilder::fill();
    let (mut start, mut some) = (0., false);
    while start < width + height {
        let band = clip_to_band(&local, start, start + thickness);
        let band: Vec<Point<Pixels>> = band
            .iter()
            .map(|&(x, y)| point(px(x + left), px(y + top)))
            .collect();
        some |= !band.is_empty();
        trace(&band, &mut lines);
        start += step;
    }
    // All of them are one path.
    if some && let Ok(path) = lines.build() {
        window.paint_path(path, line);
    }
}

/// A box filled with `ground` and crossed by hatch lines in `line`. Use it as a child of a relative box.
pub fn hatch(line: Hsla, ground: Hsla) -> impl IntoElement {
    lined(Some(ground), line, Hatch::LINE)
}

/// The hatch lines alone, with nothing under them, each `thickness` thick, 6px apart. Use it as a child of a relative
/// box.
pub fn hatch_lines(line: Hsla, thickness: f32) -> impl IntoElement {
    lined(None, line, thickness)
}

fn lined(ground: Option<Hsla>, line: Hsla, thickness: f32) -> gpui::Div {
    let lines = canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, _: &mut App| {
            paint_hatch_lines(window, bounds, line, thickness);
        },
    );
    Outline::SQUARE
        .plate(ground, None)
        .child(lines.absolute().size_full())
}

/// A circle of `radius` around `center`, built with `builder`: a fill or a stroke.
pub fn circle(center: Point<Pixels>, radius: f32, mut builder: PathBuilder) -> Option<gpui::Path> {
    let radius = px(radius);
    builder.move_to(point(center.x + radius, center.y));
    builder.arc_to(
        point(radius, radius),
        px(0.),
        false,
        true,
        point(center.x - radius, center.y),
    );
    builder.arc_to(
        point(radius, radius),
        px(0.),
        false,
        true,
        point(center.x + radius, center.y),
    );
    builder.close();
    builder.build().ok()
}

/// How thick the line of a ring is: 1.25 units of the 24 it is drawn on, as an icon's, but never thinner than a pixel.
const fn ring_width(size: f32) -> f32 {
    (size * 1.25 / 24.).max(Stroke::Hair.px())
}

fn ring_line(size: f32) -> PathBuilder {
    PathBuilder::stroke(px(ring_width(size)))
}

fn paint_circle(
    window: &mut Window,
    center: Point<Pixels>,
    radius: f32,
    builder: PathBuilder,
    color: Hsla,
) {
    if let Some(path) = circle(center, radius, builder) {
        window.paint_path(path, color);
    }
}

/// A `size` square that draws its rings through `paint`, which gets the window, the middle and the size of one grid unit.
fn ring_canvas(
    size: f32,
    paint: impl Fn(&mut Window, Point<Pixels>, f32) + 'static,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, _: &mut App| {
            paint(window, bounds.center(), size / 24.);
        },
    )
    .size(px(size))
    .flex_none()
}

/// How far the new ring's outer circle has swept out, as the draft's `sweep` keyframes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sweep {
    scale: f32,
    opacity: f32,
}

impl Sweep {
    /// Where reduced motion leaves it: at its own size and whole, since the draft does not sweep then.
    const STILL: Self = Self {
        scale: 1.,
        opacity: 1.,
    };

    /// `progress` is the eased share of the two seconds.
    fn at(progress: f32) -> Self {
        Self {
            scale: 0.35 + 0.9 * progress,
            opacity: 1. - progress,
        }
    }
}

/// The ring of something just found: a small circle in a larger one that sweeps out from it every two
/// seconds. With reduced motion the larger one stands still and whole, as the draft draws it, so a screen that must not
/// move still has the ring's shape.
#[derive(IntoElement)]
pub struct NewRing {
    size: f32,
    accent: Hsla,
}

impl NewRing {
    /// A ring `size` pixels square in `accent`.
    pub fn new(size: f32, accent: Hsla) -> Self {
        Self { size, accent }
    }
}

impl RenderOnce for NewRing {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ring = SweptRing {
            size: self.size,
            accent: self.accent,
            sweep: Sweep::STILL,
        };
        // GPUI draws a repeating animation at its start under reduced motion, which here is the outer circle at a third
        // of its size; the draft shows it whole then, so the animation is left out.
        if cx.reduce_motion() {
            return ring.into_any_element();
        }
        ring.with_animation(
            "sweep",
            Animation::new(Pace::Sweep.duration())
                .repeat()
                .with_easing(ease_out),
            |ring, progress| ring.swept(Sweep::at(progress)),
        )
        .into_any_element()
    }
}

/// The new ring with its outer circle at one point of the sweep.
#[derive(IntoElement)]
struct SweptRing {
    size: f32,
    accent: Hsla,
    sweep: Sweep,
}

impl SweptRing {
    fn swept(self, sweep: Sweep) -> Self {
        Self { sweep, ..self }
    }
}

impl RenderOnce for SweptRing {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            size,
            accent,
            sweep,
        } = self;
        ring_canvas(size, move |window, center, unit| {
            // The draft scales the circle as CSS does, so its line grows with it.
            paint_circle(
                window,
                center,
                10. * unit * sweep.scale,
                PathBuilder::stroke(px(ring_width(size) * sweep.scale)),
                accent.opacity(sweep.opacity),
            );
            paint_circle(window, center, 4.5 * unit, ring_line(size), accent);
        })
    }
}

/// The ring of something that waits for an answer: a circle open at one place, where a dot stands, and the two go round.
/// With reduced motion the dot stands still at the top.
#[derive(IntoElement)]
pub struct WaitingRing {
    size: f32,
    color: Hsla,
}

impl WaitingRing {
    /// A ring `size` pixels square in `color`.
    pub fn new(size: f32, color: Hsla) -> Self {
        Self { size, color }
    }
}

impl RenderOnce for WaitingRing {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        // Under reduced motion GPUI draws a repeating animation at its start: the dot at the top.
        TurnedRing {
            size: self.size,
            color: self.color,
            turn: 0.,
        }
        .with_animation(
            "wait",
            Animation::new(Pace::Sweep.duration()).repeat(),
            |ring, turn| TurnedRing { turn, ..ring },
        )
    }
}

/// The waiting ring with its dot a share of a turn on from the top.
#[derive(IntoElement)]
struct TurnedRing {
    size: f32,
    color: Hsla,
    turn: f32,
}

/// How far to each side of its dot the waiting ring is open, as an angle.
const OPEN: f32 = 0.75;

impl RenderOnce for TurnedRing {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self { size, color, turn } = self;
        ring_canvas(size, move |window, center, unit| {
            let radius = 8. * unit;
            let on_ring = |angle: f32| {
                let (across, down) = (turn * std::f32::consts::TAU + angle).sin_cos();
                point(center.x + px(radius * across), center.y - px(radius * down))
            };
            let mut line = ring_line(size);
            line.move_to(on_ring(OPEN));
            line.arc_to(
                point(px(radius), px(radius)),
                px(0.),
                true,
                true,
                on_ring(-OPEN),
            );
            if let Ok(path) = line.build() {
                window.paint_path(path, color);
            }
            paint_circle(window, on_ring(0.), 2.5 * unit, PathBuilder::fill(), color);
        })
    }
}

/// The ring of something that failed: a circle with a cross in it.
pub fn failed_ring(size: f32, color: Hsla) -> impl IntoElement {
    ring_canvas(size, move |window, center, unit| {
        paint_circle(window, center, 8. * unit, ring_line(size), color);
        let arm = px(3.2 * unit);
        let mut cross = ring_line(size);
        for side in [1., -1.] {
            cross.move_to(point(center.x - arm, center.y - arm * side));
            cross.line_to(point(center.x + arm, center.y + arm * side));
        }
        if let Ok(path) = cross.build() {
            window.paint_path(path, color);
        }
    })
}

/// How much of its colour a faint ring keeps: the set-aside and the offline rings. Drawn in `muted`, they keep 3:1 on
/// the panel and on the ground.
pub(crate) const FAINT_RING: f32 = 0.8;

/// The ring of something set aside: a small hollow circle, faint.
pub fn empty_ring(size: f32, color: Hsla) -> impl IntoElement {
    ring_canvas(size, move |window, center, unit| {
        paint_circle(
            window,
            center,
            3. * unit,
            ring_line(size),
            color.opacity(FAINT_RING),
        );
    })
}

/// The ring of something that is not there now: a dashed circle, faint.
pub fn offline_ring(size: f32, color: Hsla) -> impl IntoElement {
    ring_canvas(size, move |window, center, unit| {
        let dashes = [px(2.5 * unit), px(2.5 * unit)];
        paint_circle(
            window,
            center,
            7.5 * unit,
            ring_line(size).dash_array(&dashes),
            color.opacity(FAINT_RING),
        );
    })
}

/// The ring of something that is on: a circle with a dot in it.
pub fn live_ring(size: f32, color: Hsla) -> impl IntoElement {
    ring_canvas(size, move |window, center, unit| {
        paint_circle(window, center, 8. * unit, ring_line(size), color);
        paint_circle(window, center, 2.5 * unit, PathBuilder::fill(), color);
    })
}
