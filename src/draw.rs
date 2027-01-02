//! CSS gave the web draft these shapes for free: 45-degree cut corners and rings. GPUI draws them as paths, each in a
//! canvas that fills its parent.

use gpui::{
    Animation, AnimationExt as _, App, Bounds, BoxShadow, FocusHandle, Hsla, InteractiveElement,
    IntoElement, ParentElement, PathBuilder, Pixels, Point, RenderOnce, SharedString, Styled,
    Window, canvas, div, point, prelude::FluentBuilder as _, px,
};

use crate::motion::{Pace, ease_out};

/// The steps of form, from [`crate::theme`]: how deep a corner is cut ([`Chamfer`]), how far a shadow falls ([`Lift`]), how
/// thick a line is ([`Stroke`]), how close hatching stands ([`Hatch`]), how large a dot is ([`Dot`]) and how much of itself
/// a thing that is not now keeps ([`Fade`]).
pub use crate::theme::{Chamfer, Dot, Fade, Hatch, Lift, Stroke};
pub use saseon_core::geometry::Cut;

mod control;
mod dots;
mod outline;
pub(crate) use control::{ControlFace, Made};
pub(crate) use outline::Outline;

pub use dots::field;
#[cfg(feature = "parts")]
pub(crate) use dots::{Hole, Lattice, Room, field_round, paint_field};

/// How high a filled shape is, in pixels, before its corner is cut: a mark under it is square.
#[cfg(feature = "parts")]
pub(crate) const SMALLEST_PLATE: f32 = 24.;

/// The one cut a plate has, at its top right, as deep as `chamfer` says. A shape that is only a line has none
/// ([`Cut::default`]).
pub fn cut(chamfer: Chamfer) -> Cut {
    Cut::top_right(chamfer.px())
}

/// The distance along each side from a new corner to its diagonal.
pub(crate) fn inset_cut(size: f32, inset: f32) -> f32 {
    if size > 0. {
        (size - inset * (std::f32::consts::SQRT_2 - 1.)).max(0.)
    } else {
        0.
    }
}

/// The corners of a box shrunk by `inset`, with the cuts.
pub(crate) fn outline(bounds: Bounds<Pixels>, inset: f32, cut: Cut) -> Vec<Point<Pixels>> {
    let (left, top) = (
        f32::from(bounds.origin.x) + inset,
        f32::from(bounds.origin.y) + inset,
    );
    let (right, bottom) = (
        f32::from(bounds.origin.x + bounds.size.width) - inset,
        f32::from(bounds.origin.y + bounds.size.height) - inset,
    );
    let top_left = inset_cut(cut.top_left, inset);
    let top_right = inset_cut(cut.top_right, inset);
    let bottom_right = inset_cut(cut.bottom_right, inset);
    let bottom_left = inset_cut(cut.bottom_left, inset);
    let mut corners = Vec::with_capacity(8);
    corners.push(point(px(left + top_left), px(top)));
    corners.push(point(px(right - top_right), px(top)));
    if top_right > 0. {
        corners.push(point(px(right), px(top + top_right)));
    }
    corners.push(point(px(right), px(bottom - bottom_right)));
    if bottom_right > 0. {
        corners.push(point(px(right - bottom_right), px(bottom)));
    }
    corners.push(point(px(left + bottom_left), px(bottom)));
    if bottom_left > 0. {
        corners.push(point(px(left), px(bottom - bottom_left)));
    }
    if top_left > 0. {
        corners.push(point(px(left), px(top + top_left)));
    }
    corners
}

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

/// The brackets round what is chosen where it stands free, on a board or a canvas: four corners of two bars each, 6px
/// outside of their parent, which is `relative`. Draw them in the ink. In a list or a bar what is chosen is the plate.
pub fn brackets(color: Hsla) -> impl IntoElement {
    let bar = |width: f32, height: f32| div().absolute().w(px(width)).h(px(height)).bg(color);
    let across = || bar(BRACKET_LENGTH, Stroke::Mark.px());
    let down = || bar(Stroke::Mark.px(), BRACKET_LENGTH);
    div()
        .absolute()
        .inset(px(-BRACKET_REACH))
        .child(across().top_0().left_0())
        .child(down().top_0().left_0())
        .child(across().top_0().right_0())
        .child(down().top_0().right_0())
        .child(across().bottom_0().right_0())
        .child(down().bottom_0().right_0())
        .child(across().bottom_0().left_0())
        .child(down().bottom_0().left_0())
}

/// The corners of a field in the style round it.
pub(crate) fn field_radius(cx: &App) -> Pixels {
    Outline::current(cx, Chamfer::Key, false).radius()
}

/// How long a bracket's arms are, and how far outside it stands.
const BRACKET_LENGTH: f32 = 9.;
const BRACKET_REACH: f32 = 6.;

/// The gap between an element and its focus ring, and the ring's line width, as in the draft's `:focus-visible`.
const RING_GAP: f32 = 3.;
const RING_WIDTH: f32 = Stroke::Line.px();
/// How far the ring's outer edge is from the element: the canvas that draws it is this much bigger on every side.
const RING_REACH: f32 = RING_GAP + RING_WIDTH;

/// The line's middle: the gap and half of the line's width out from the element, with the cuts going round.
fn focus_ring_outline(element: Bounds<Pixels>, cut: Cut) -> Vec<Point<Pixels>> {
    let middle = RING_GAP + RING_WIDTH / 2.;
    outline(element.dilate(px(middle)), 0., cut.grown(middle))
}

/// Whether a ring shows on `handle`: where the keyboard has taken the focus, not where a press has. This is the draft's
/// `:focus-visible`.
pub fn focus_visible(handle: &FocusHandle, window: &Window) -> bool {
    handle.is_focused(window) && window.last_input_was_keyboard()
}

/// A ring 3px outside the element it is a child of, as the draft draws `:focus-visible`: 1.5px, following the element's
/// cuts. Draw it in [`crate::theme::Theme::ring`], the one colour of the focus ring. The parent must be `relative` and
/// `cut` its own.
/// One without cuts follows the corners of the style round it.
pub fn focus_ring(cut: Cut, color: Hsla) -> impl IntoElement {
    outline::Ring { cut, color }
}

/// [`focus_ring`] round a round element.
pub(crate) fn focus_circle(color: Hsla) -> impl IntoElement {
    ring_outside(color, |element| {
        let radius = f32::from(element.size.width) / 2. + RING_GAP + RING_WIDTH / 2.;
        circle(
            element.center(),
            radius,
            PathBuilder::stroke(px(RING_WIDTH)),
        )
    })
}

/// The line `ring` gives for the parent's box, painted in `color` in the room of the focus ring round it.
fn ring_outside(
    color: Hsla,
    ring: impl Fn(Bounds<Pixels>) -> Option<gpui::Path> + 'static,
) -> impl IntoElement {
    div()
        .absolute()
        .inset(px(-RING_REACH))
        .debug_selector(|| "focus-ring".to_owned())
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window: &mut Window, _: &mut App| {
                    if let Some(path) = ring(bounds.dilate(px(-RING_REACH))) {
                        window.paint_path(path, color);
                    }
                },
            )
            .size_full(),
        )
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

/// The dashes of a dashed plate border, measured on the draft's picture of Chrome's 1px `dashed` border: 5px a period,
/// 3.4 of it drawn.
const BORDER_DASH: [f32; 2] = [3.4, 1.6];

/// A cut-corner plate: a fill, then a 1px border that follows the cut. Use it as the first child of a relative box.
pub fn plate(cut: Cut, fill: Option<Hsla>, border: Option<Hsla>) -> impl IntoElement {
    edged_plate(cut, fill, border.map(Border::Solid))
}

/// A plate's fill and line, what a control with cut corners has in one of its states.
#[derive(Clone, Copy, Default)]
pub(crate) struct Face {
    pub(crate) fill: Option<Hsla>,
    pub(crate) line: Option<Hsla>,
}

impl Face {
    fn plate(self, cut: Cut) -> gpui::Div {
        div()
            .absolute()
            // Over the control's border, which draws nothing.
            .top(px(-1.))
            .left(px(-1.))
            .right(px(-1.))
            .bottom(px(-1.))
            // A line of the fill's own colour says nothing, and over it, where both are faded, it would show.
            .child(plate(
                cut,
                self.fill,
                self.line.filter(|line| Some(*line) != self.fill),
            ))
    }
}

/// How a control with cut corners is drawn at rest, under the pointer and held down. A fill and a border of GPUI's are a
/// rectangle, so what they would paint of a square control these paint of a cut one.
#[derive(Clone, Copy)]
pub(crate) struct Faces {
    pub(crate) rest: Face,
    pub(crate) hover: Face,
    pub(crate) held: Face,
}

/// The plate under a row that is chosen, cut as deep as `chamfer` says: the row's first child, which is `relative`. It
/// goes `foot` below the inside of the row, over the line there. The row's words are drawn as they stand on it
/// ([`crate::theme::on_plate`]).
pub(crate) fn chosen_plate(chamfer: Chamfer, foot: f32, fill: Hsla) -> gpui::Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom(px(-foot))
        .child(outline::Choice { chamfer, fill })
}

/// The hover of a row follows its plate, including the style of its scope.
pub(crate) const ROW_HOVER: &str = "saseon-row-hover";

pub(crate) fn hover_plate(chamfer: Chamfer, fill: Hsla) -> impl IntoElement {
    chosen_plate(chamfer, 0., fill)
        .invisible()
        .group_hover(ROW_HOVER, gpui::StyleRefinement::visible)
}

impl Faces {
    /// The first children of a control that is `group`, is `relative` and has a 1px border. One that is not `live` stays
    /// as it is at rest. Whether it is `held` down the control says: GPUI tells nothing that is not drawn of a press.
    /// The states differ in colour alone: the outline is the same in each.
    pub(crate) fn plates(
        self,
        cut: Cut,
        group: &SharedString,
        live: bool,
        held: bool,
    ) -> impl IntoElement + use<> {
        let over = group.clone();
        div()
            .absolute()
            .inset_0()
            .when(!held, |plates| plates.child(self.rest.plate(cut)))
            .when(live && !held, |plates| {
                plates.child(
                    self.hover
                        .plate(cut)
                        .invisible()
                        .group_hover(over, gpui::StyleRefinement::visible),
                )
            })
            .when(held, |plates| plates.child(self.held.plate(cut)))
    }
}

/// A plate whose border may be dashed.
pub fn edged_plate(cut: Cut, fill: Option<Hsla>, border: Option<Border>) -> impl IntoElement {
    Outline::Cut(cut).plate(fill, border)
}

fn shaped_plate(shape: Outline, fill: Option<Hsla>, border: Option<Border>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, _: &mut App| {
            if let Some(fill) = fill
                && let Some(path) = polygon(&shape.points(bounds, 0.), PathBuilder::fill())
            {
                window.paint_path(path, fill);
            }
            if let Some(border) = border {
                let (color, line) = match border {
                    Border::Solid(color) => (color, PathBuilder::stroke(px(Stroke::Hair.px()))),
                    Border::Dashed(color) => (
                        color,
                        PathBuilder::stroke(px(Stroke::Hair.px())).dash_array(&BORDER_DASH.map(px)),
                    ),
                };
                if let Some(path) = polygon(&shape.points(bounds, 0.5), line) {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// What a box that floats casts on what is under it: the box's own shape in `color`, `lift` to the right and as far down,
/// with an edge as hard as the box's. `color` lets what is under it show ([`Theme::shadow`](crate::theme::Theme::shadow),
/// and on a veil [`Theme::deep_shadow`](crate::theme::Theme::deep_shadow)). Use it as a child of a relative box, before
/// the [`plate`] it is cast by. It paints outside of the box, takes no room and does not hear the pointer.
///
/// ```
/// use saseon::{IntoElement, ParentElement as _, Styled as _, div};
/// use saseon::draw::{Chamfer, Lift, cut, plate, shadow};
/// use saseon::theme::Theme;
///
/// # fn view(theme: &Theme) -> impl IntoElement {
/// let corner = cut(Chamfer::Row);
/// div()
///     .relative()
///     .child(shadow(corner, Lift::Float, theme.shadow()))
///     .child(plate(corner, Some(theme.panel()), Some(theme.ink())))
/// # }
/// ```
pub fn shadow(cut: Cut, lift: Lift, color: Hsla) -> impl IntoElement {
    Outline::Cut(cut).shadow(lift, color)
}

/// [`shadow`] as a style takes it, for a box with square corners that draws its own ground.
pub(crate) fn square_shadow(lift: Lift, color: Hsla) -> BoxShadow {
    let by = px(lift.px());
    BoxShadow {
        color,
        offset: point(by, by),
        blur_radius: px(0.),
        spread_radius: px(0.),
        inset: false,
    }
}

/// The shadow of a rounded box: a wide one below it, and a close one that parts it from what it stands on.
pub(crate) fn soft_shadows(lift: Lift, color: Hsla) -> [BoxShadow; 2] {
    let cast = |share: f32, down: f32, blur: f32| BoxShadow {
        color: color.opacity(share),
        offset: point(px(0.), px(down)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    };
    [
        cast(0.7, lift.px() * 0.8, lift.px() * 2.4),
        cast(0.4, 1., 3.),
    ]
}

/// The shadows of a box that draws its own ground, in the way of its corners.
pub(crate) fn box_shadows(shape: Outline, lift: Lift, color: Hsla) -> Vec<BoxShadow> {
    match shape {
        Outline::Rounded(_) => soft_shadows(lift, color).to_vec(),
        Outline::Cut(_) => vec![square_shadow(lift, color)],
    }
}

/// What lies past a box's cut corners, painted in `behind`: the colour the box stands on. A picture that fills a box
/// to its edge would show in the corners the plate cuts; this, over the picture and under the line, cuts it as well.
/// Use it as a child of a relative box.
pub fn cut_away(cut: Cut, behind: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, _: &mut App| {
            let (left, top) = (bounds.origin.x, bounds.origin.y);
            let (right, bottom) = (left + bounds.size.width, top + bounds.size.height);
            let corners = [
                (cut.top_left, point(left, top), (1., 1.)),
                (cut.top_right, point(right, top), (-1., 1.)),
                (cut.bottom_right, point(right, bottom), (-1., -1.)),
                (cut.bottom_left, point(left, bottom), (1., -1.)),
            ];
            for (size, corner, (x, y)) in corners {
                if size <= 0. {
                    continue;
                }
                let triangle = [
                    corner,
                    point(corner.x + px(size * x), corner.y),
                    point(corner.x, corner.y + px(size * y)),
                ];
                if let Some(path) = polygon(&triangle, PathBuilder::fill()) {
                    window.paint_path(path, behind);
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Which square corner a mark stands in.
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

/// The crosshairs of a box whose line is drawn by `plate`.
///
/// The draft's Marks stand 6px inside the CSS border, so 7px from the outside edge; a plate draws its line over the
/// box's own edge and takes no room, so this layer stands 1px inside the box and puts the marks in it.
pub fn marks_inside_plate(corners: &[Corner], color: Hsla) -> impl IntoElement {
    div()
        .absolute()
        .top(px(1.))
        .left(px(1.))
        .right(px(1.))
        .bottom(px(1.))
        .children(corners.iter().map(|&corner| mark(corner, color)))
}

const MARK_SIZE: f32 = 9.;
const MARK_INSET: f32 = 6.;

/// A crosshair, 9px wide of two thin lines, standing 6px in from a square corner of the box it is a child of.
pub fn mark(corner: Corner, color: Hsla) -> impl IntoElement {
    let line = || div().absolute().bg(color);
    let middle = px((MARK_SIZE - 1.) / 2.);
    let cross = div()
        .absolute()
        .size(px(MARK_SIZE))
        .child(line().left(middle).top_0().w(px(1.)).h(px(MARK_SIZE)))
        .child(line().top(middle).left_0().h(px(1.)).w(px(MARK_SIZE)));
    let cross = cross.debug_selector(|| "mark".to_owned());
    match corner {
        Corner::TopLeft => cross.top(px(MARK_INSET)).left(px(MARK_INSET)),
        Corner::TopRight => cross.top(px(MARK_INSET)).right(px(MARK_INSET)),
        Corner::BottomRight => cross.bottom(px(MARK_INSET)).right(px(MARK_INSET)),
        Corner::BottomLeft => cross.bottom(px(MARK_INSET)).left(px(MARK_INSET)),
    }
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

/// Clockwise edges in window coordinates have their interior on the right.
pub(crate) fn inside_polygon(point: Point<Pixels>, corners: &[Point<Pixels>]) -> bool {
    corners.len() >= 3
        && corners.iter().enumerate().all(|(i, &from)| {
            let edge = corners[(i + 1) % corners.len()] - from;
            let at = point - from;
            f32::from(edge.x) * f32::from(at.y) >= f32::from(edge.y) * f32::from(at.x)
        })
}

/// The part of the convex polygon `inner` that is inside of the convex polygon `outer`, both clockwise.
pub(crate) fn clip_to_polygon(
    inner: &[Point<Pixels>],
    outer: &[Point<Pixels>],
) -> Vec<Point<Pixels>> {
    let xy = |corner: &Point<Pixels>| (f32::from(corner.x), f32::from(corner.y));
    let mut kept: Vec<Xy> = inner.iter().map(xy).collect();
    for (index, from) in outer.iter().enumerate() {
        let (from, to) = (xy(from), xy(&outer[(index + 1) % outer.len()]));
        kept = clip_to_side(&kept, |(x, y)| {
            (to.0 - from.0) * (y - from.1) - (to.1 - from.1) * (x - from.0)
        });
    }
    kept.into_iter().map(|(x, y)| point(px(x), px(y))).collect()
}

/// The part of a convex polygon between the lines `x + y = low` and `x + y = high`. Empty when none is.
fn clip_to_band(polygon: &[Xy], low: f32, high: f32) -> Vec<Xy> {
    let above = clip_to_side(polygon, |(x, y)| x + y - low);
    if above.is_empty() {
        return above;
    }
    clip_to_side(&above, |(x, y)| high - (x + y))
}

/// Paints the hatch lines of `line` across a cut-corner box, each `thickness` thick across the line: the draft's `hatch`,
/// `repeating-linear-gradient(135deg, hair 0 1.4px, panel 1.4px 6px)`, whose lines are counted from the box's top left.
fn paint_hatch_lines(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    shape: Outline,
    line: Hsla,
    thickness: f32,
) {
    let (left, top) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let local: Vec<Xy> = shape
        .points(bounds, 0.)
        .iter()
        .map(|corner| (f32::from(corner.x) - left, f32::from(corner.y) - top))
        .collect();
    // A line's thickness is measured across it, which is root 2 shorter than along `x + y`.
    let (step, thickness) = (
        Hatch::PERIOD * std::f32::consts::SQRT_2,
        thickness * std::f32::consts::SQRT_2,
    );
    let reach = f32::from(bounds.size.width + bounds.size.height);
    let mut start = 0.;
    while start < reach {
        let band = clip_to_band(&local, start, start + thickness);
        let band: Vec<Point<Pixels>> = band
            .iter()
            .map(|&(x, y)| point(px(x + left), px(y + top)))
            .collect();
        if let Some(path) = polygon(&band, PathBuilder::fill()) {
            window.paint_path(path, line);
        }
        start += step;
    }
}

/// A cut-corner box filled with `ground` and crossed by the draft's hatch lines in `line`. Use it as a child of a
/// relative box, under the border.
pub fn hatch(cut: Cut, line: Hsla, ground: Hsla) -> impl IntoElement {
    shaped_hatch(Outline::Cut(cut), Some(ground), line, Hatch::LINE)
}

pub(crate) fn shaped_hatch(
    shape: Outline,
    ground: Option<Hsla>,
    line: Hsla,
    thickness: f32,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, _: &mut App| {
            if let Some(ground) = ground
                && let Some(path) = polygon(&shape.points(bounds, 0.), PathBuilder::fill())
            {
                window.paint_path(path, ground);
            }
            paint_hatch_lines(window, bounds, shape, line, thickness);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The hatch lines alone, with nothing under them: a cut-corner box crossed by lines of `line`, each `thickness`
/// thick, 6px apart. Use it as a child of a relative box.
pub fn hatch_lines(cut: Cut, line: Hsla, thickness: f32) -> impl IntoElement {
    shaped_hatch(Outline::Cut(cut), None, line, thickness)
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

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Bounds, Context, Pixels, Render, TestAppContext, VisualTestContext,
        Window, point, px, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::test::SceneTest;
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// Each piece of the line language once, in the colours the draft draws it with.
    struct Pieces;

    impl Render for Pieces {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
            let at = |x: f32, y: f32, width: f32, height: f32| {
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(width))
                    .h(px(height))
            };
            div()
                .size_full()
                .child(at(10., 10., 80., 40.).child(plate(
                    Cut::bottom_right(9.),
                    Some(theme.panel()),
                    Some(theme.ink()),
                )))
                .child(at(100., 10., 80., 40.).child(edged_plate(
                    Cut::top_right(12.),
                    None,
                    Some(Border::Dashed(theme.muted())),
                )))
                .child(at(190., 10., 60., 40.).child(hatch(
                    Cut::bottom_right(14.),
                    theme.hair(),
                    theme.panel(),
                )))
                .child(
                    at(10., 60., 60., 60.)
                        .child(plate(
                            Cut::default(),
                            Some(theme.panel()),
                            Some(theme.hair()),
                        ))
                        .child(marks_inside_plate(
                            &[Corner::TopLeft, Corner::BottomRight],
                            theme.hair(),
                        )),
                )
                .child(
                    at(90., 70., 40., 24.).child(focus_ring(Cut::bottom_right(6.), theme.ring())),
                )
                .child(
                    at(150., 70., 120., 22.)
                        .flex()
                        .gap(px(8.))
                        .child(NewRing::new(22., theme.accent()))
                        .child(live_ring(22., theme.ink()))
                        .child(offline_ring(22., theme.muted()))
                        .child(empty_ring(22., theme.muted())),
                )
                .child(
                    at(10., 135., 80., 40.)
                        .child(shadow(cut(Chamfer::Row), Lift::Float, theme.shadow()))
                        .child(plate(
                            cut(Chamfer::Row),
                            Some(theme.panel()),
                            Some(theme.ink()),
                        )),
                )
        }
    }

    #[test]
    fn every_piece_keeps_its_scene() {
        let mut scene = SceneTest::new(Assets);
        // The new ring stands whole instead of at some point of its sweep.
        scene.app().update(|cx| cx.set_reduce_motion(true));
        insta::assert_snapshot!(
            "scene_pieces",
            scene.draw(size(px(280.), px(195.)), |_, cx| cx.new(|_| Pieces))
        );
    }

    struct PlateWithMark;

    impl Render for PlateWithMark {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
            div().absolute().left(px(30.)).top(px(40.)).child(
                div()
                    .debug_selector(|| "box".to_owned())
                    .relative()
                    .size(px(100.))
                    .child(plate(
                        Cut::default(),
                        Some(theme.panel()),
                        Some(theme.ink()),
                    ))
                    .child(marks_inside_plate(&[Corner::TopLeft], theme.hair())),
            )
        }
    }

    struct OneNewRing;

    impl Render for OneNewRing {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            NewRing::new(22., Theme::new(&Scheme::SASEON, ThemeMode::Light).accent())
        }
    }

    /// How many frame callbacks are waiting after the ring is drawn: more than none means it asked for another frame.
    fn frames_asked_for(cx: &mut TestAppContext) -> usize {
        let (_ring, window) = cx.add_window_view(|_, _| OneNewRing);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        window.update(Window::simulate_next_frame)
    }

    #[test]
    fn the_sweep_grows_from_a_third_and_fades_out() {
        for (progress, scale, opacity) in [(0., 0.35, 1.), (0.5, 0.8, 0.5), (1., 1.25, 0.)] {
            let sweep = Sweep::at(progress);
            assert!((sweep.scale - scale).abs() < 1e-6, "scale at {progress}");
            assert!(
                (sweep.opacity - opacity).abs() < 1e-6,
                "opacity at {progress}"
            );
        }
    }

    #[gpui::test]
    fn a_new_ring_keeps_drawing_while_it_sweeps(cx: &mut TestAppContext) {
        assert!(frames_asked_for(cx) > 0);
    }

    #[gpui::test]
    fn with_reduced_motion_a_new_ring_stands_still(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_reduce_motion(true));

        assert_eq!(frames_asked_for(cx), 0);
    }

    #[gpui::test]
    fn a_mark_inside_a_plate_stands_seven_pixels_in(cx: &mut TestAppContext) {
        let (_probe, window) = cx.add_window_view(|_, _| PlateWithMark);
        window.run_until_parked();
        let mut window: VisualTestContext = window.clone();

        let outer = window.debug_bounds("box").expect("the box is drawn");
        let mark = window.debug_bounds("mark").expect("the mark is drawn");

        assert_eq!(mark.origin, outer.origin + point(px(7.), px(7.)));
        assert_eq!(mark.size, size(px(9.), px(9.)));
    }

    /// The area of a polygon, by the shoelace formula.
    fn area(polygon: &[Xy]) -> f32 {
        let twice: f32 = polygon
            .iter()
            .enumerate()
            .map(|(index, &(x0, y0))| {
                let (x1, y1) = polygon[(index + 1) % polygon.len()];
                x0 * y1 - x1 * y0
            })
            .sum();
        twice.abs() / 2.
    }

    #[test]
    fn a_hatch_band_is_clipped_to_the_cut_corner() {
        // A 10 by 10 box with its top right corner cut by 4.
        let cut_box = [(0., 0.), (6., 0.), (10., 4.), (10., 10.), (0., 10.)];

        let band = clip_to_band(&cut_box, 6., 10.);

        // The band between x + y = 6 and x + y = 10 is 32 of the square; the cut takes 4 of it.
        assert!((area(&band) - 28.).abs() < 1e-3, "got {}", area(&band));
        for (x, y) in band {
            assert!(
                (6. - 1e-3..=10. + 1e-3).contains(&(x + y)),
                "({x}, {y}) is in the band"
            );
            assert!(x - y <= 6. + 1e-3, "({x}, {y}) is not in the cut corner");
        }
        assert!(
            clip_to_band(&cut_box, 40., 41.).is_empty(),
            "a band past the box has nothing"
        );
    }

    #[test]
    fn a_shadow_falls_at_45_degrees_and_the_cut_goes_on_in_it() {
        let float = Bounds::new(point(px(20.), px(10.)), size(px(200.), px(80.)));
        let shape = Outline::Cut(cut(Chamfer::Row));

        for lift in Lift::ALL {
            let [fallen, covered] = shape.cast(float, lift);

            let by = point(px(lift.px()), px(lift.px()));
            let own = shape.points(float, 0.);
            assert_eq!(fallen, own.iter().map(|at| *at + by).collect::<Vec<_>>());
            // The line of the cut, x - y, is one line for both.
            let line = |corners: &[Point<Pixels>]| [corners[1], corners[2]].map(|at| at.x - at.y);
            assert_eq!(line(&fallen), line(&own));
            // What the box covers is left out, short of the pixel that goes under its edge.
            let inner = float.dilate(px(-1.));
            assert!(covered.len() >= 4, "{covered:?}");
            for corner in covered {
                assert!(corner.x >= inner.left() && corner.x <= inner.right());
                assert!(corner.y >= inner.top() && corner.y <= inner.bottom());
                assert!(corner.x >= float.left() + by.x && corner.y >= float.top() + by.y);
            }
        }
    }

    #[test]
    fn a_box_smaller_than_its_lift_covers_nothing_of_its_shadow() {
        let mark = Bounds::new(point(px(0.), px(0.)), size(px(9.), px(9.)));

        let [fallen, covered] = Outline::Cut(Cut::default()).cast(mark, Lift::Float);

        assert_eq!(fallen.len(), 4);
        assert!(covered.is_empty(), "{covered:?}");
    }

    #[test]
    fn the_window_cut_trims_the_top_right_and_bottom_left_corners() {
        let window = Bounds::new(point(px(0.), px(0.)), size(px(100.), px(50.)));

        let corners = outline(window, 0., Cut::top_right_and_bottom_left(10.));

        assert_eq!(
            corners,
            [
                point(px(0.), px(0.)),
                point(px(90.), px(0.)),
                point(px(100.), px(10.)),
                point(px(100.), px(50.)),
                point(px(10.), px(50.)),
                point(px(0.), px(40.)),
            ]
        );
    }

    #[test]
    fn a_focus_ring_keeps_its_cut_parallel_three_pixels_out() {
        let element = Bounds::new(point(px(20.), px(10.)), size(px(100.), px(50.)));

        let ring = focus_ring_outline(element, Cut::bottom_right(9.));

        // The line's middle: 3px of gap and half of the 1.5px line.
        let out = 3.75;
        let (left, top, right, bottom) = (20. - out, 10. - out, 120. + out, 60. + out);
        let near = |a: Pixels, b: f32| (f32::from(a) - b).abs() < 1e-3;
        assert_eq!(ring.len(), 5, "four sides and one cut");
        assert!(near(ring[0].x, left) && near(ring[0].y, top), "top left");
        assert!(near(ring[1].x, right) && near(ring[1].y, top), "top right");
        let (cut_start, cut_end) = (ring[2], ring[3]);
        assert!(near(cut_start.x, right), "the cut starts on the right side");
        assert!(near(cut_end.y, bottom), "and ends on the bottom side");
        let (dx, dy) = (
            f32::from(cut_start.x - cut_end.x),
            f32::from(cut_end.y - cut_start.y),
        );
        assert!((dx - dy).abs() < 1e-3, "the cut stays at 45 degrees");
        // Distance from the element's own cut edge, x + y = 120 + 60 - 9.
        let distance =
            (f32::from(cut_start.x + cut_start.y) - (120. + 60. - 9.)) / std::f32::consts::SQRT_2;
        assert!(
            (distance - out).abs() < 1e-3,
            "the cut is {out}px from the element's, got {distance}"
        );
    }
}
