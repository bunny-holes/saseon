//! A board in dots: one lattice over all of it, a cell so many half steps large, and what stands in a cell a small
//! screen of dots on it.

use std::ops::RangeInclusive;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, Bounds, ElementId, FillOptions, FillRule, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, PathBuilder, PathStyle, Pixels, Point, Position,
    Style, Window, fill, point, px, relative, size,
};

use super::{Cell, Grid};
use crate::Placement;
use crate::draw::{Dot, Lattice, Room, Stroke, circle, paint_field};
use crate::text::Step;
use crate::theme::Theme;

/// How many half steps a cell is across and down.
pub(super) const ACROSS: f32 = 32.;
pub(super) const DOWN: f32 = 28.;
/// How large a half step gets, in pixels. In a larger window the field goes on round the cells: a name is as large as
/// ever, and dots much larger than its strokes are no screen any more.
const LARGEST: f32 = 10.;
/// The dots of a screen in its cell, from the first to the last each way.
const COLUMNS: RangeInclusive<i16> = 4..=28;
const ROWS: RangeInclusive<i16> = 5..=21;
/// A dot further right than it is down by more than this is cut away: the corner at the top right.
const CORNER: i16 = 18;
/// The dots of the foot a screen stands on.
const FOOT: [(i16, i16); 8] = [
    (16, 22),
    (15, 23),
    (17, 23),
    (12, 24),
    (14, 24),
    (16, 24),
    (18, 24),
    (20, 24),
];
/// A screen's box goes this far round its outermost dots.
const ROUND: f32 = 0.5;
/// The box, in half steps.
const WIDTH: f32 = 25.;
const HEIGHT: f32 = 17.;
/// How much of its width the box's cut takes: from a line half a step out from the last dots there.
pub(super) const CUT: f32 = 5. / WIDTH;
/// Where what stands under a screen begins, as a share of the box's height: under its foot, and with none.
pub(super) const UNDER_FOOT: f32 = (24. + 2. * ROUND - 4.5) / HEIGHT;
pub(super) const UNDER_SCREEN: f32 = (21. + 2. * ROUND - 4.5) / HEIGHT;

/// How much of a screen's width its name may take before it is cut short: all but the outermost dots of its rows.
pub(super) const NAME: f32 = 22. / WIDTH;
/// The least half step, in pixels, whose screens have room for a name in the size of a thing's.
const ROOMY: f32 = 5.;
/// The room round a name in which no dot stands, across and up and down, in half steps. Across it is less where it would
/// take the outermost dot of a row, which keeps the screen's shape, down to `CLEAR_LEAST`.
const CLEAR: (f32, f32) = (2.9, 0.5);
const CLEAR_LEAST: f32 = 0.6;
const KEPT: f32 = 2.;
/// The same round a mark, and round the words of a join.
pub(super) const CLEAR_MARK: (f32, f32) = (0.6, 0.4);
const CLEAR_WORDS: (f32, f32) = (0.4, 0.);
/// How far from the pointer dots swell, in half steps.
const SWELL: f32 = 11.;
/// The pointer on a screen: its radius, and the ground that shows round it.
const POINTER: f32 = 7.;
const POINTER_GAP: f32 = 4.;
/// How far the brackets round a chosen screen stand out of its box, and how long their arms are, in half steps.
const BRACKETS_OUT: f32 = 1.3;
const BRACKETS_ARM: f32 = 2.75;
/// How far a wall's middle stands out of the last dots, in half steps.
const WALL_OUT: f32 = 1.56;
/// The crosshair in a free cell, in half steps: its ring, and where its ticks begin and end.
const CROSSHAIR: f32 = 1.67;
const TICKS: (f32, f32) = (1.3, 2.67);

/// How far off the dots of the screens a join between them stops.
const JOIN_OFF: f32 = 1.25;
/// The ring of a join and the dot in a live one, in half steps, and what a join that is down skips.
const RING: f32 = 1.5;
const RING_DOT: f32 = 0.52;
const DOWN_DASH: [f32; 2] = [4., 4.];
const DOWN_RING_DASH: [f32; 2] = [3.5, 3.5];
/// How far a join's words stand from its ring: over it, and beside it.
const WORDS_OVER: f32 = 6.;
const WORDS_BESIDE: f32 = 14.;

impl Grid {
    /// The lattice of a board drawn in `board`: the largest whose cells fit in it, up to [`LARGEST`], with the cells in
    /// its middle.
    pub(super) fn lattice(self, board: Bounds<Pixels>, scale: f32) -> Lattice {
        let (across, down) = (
            ACROSS * f32::from(self.columns),
            DOWN * f32::from(self.rows),
        );
        let half = f32::min(
            f32::from(board.size.width) / across,
            f32::from(board.size.height) / down,
        )
        .min(LARGEST);
        // How large a half step is on whole pixels is known first, then where the cells stand.
        let half = Lattice::new(board.origin, half, scale).half();
        let set_in = |room: Pixels, cells: f32| (room - px(cells * half)) / 2.;
        let zero = point(
            board.origin.x + set_in(board.size.width, across),
            board.origin.y + set_in(board.size.height, down),
        );
        Lattice::new(zero, half, scale)
    }

    /// The cell `position` is in on a board that stands on `lattice`; one past the last cell's edge is in that cell.
    pub(super) fn cell_on(self, lattice: Lattice, position: Point<Pixels>) -> Cell {
        let from = position - lattice.at(0., 0.);
        let index = |along: Pixels, length: f32, count: u16| {
            let cells = (f32::from(along) / (length * lattice.half())).floor();
            // Below 0 it is 0, as the cast has it.
            (cells as u16).min(count.saturating_sub(1))
        };
        Cell::new(
            index(from.x, ACROSS, self.columns),
            index(from.y, DOWN, self.rows),
        )
    }
}

/// How large a half step is, in pixels, for what stands on a lattice to know when it is laid out.
pub(super) type HalfStep = Rc<std::cell::Cell<f32>>;

/// The step of a name on a screen whose half step is `half`. In a small cell it is as large as in a row, so that the
/// name is whole and the dots round it are still a screen.
pub(super) fn name_step(half: f32) -> Step {
    if half < ROOMY {
        Step::Strong
    } else {
        Step::Name
    }
}

/// Where `(a, b)` of a cell stands on the board's lattice.
fn in_cell(cell: Cell, a: f32, b: f32) -> (f32, f32) {
    (
        f32::from(cell.column()) * ACROSS + a,
        f32::from(cell.row()) * DOWN + b,
    )
}

/// Dots of one colour, painted as one path: in an unoptimised build 170 of them take half a millisecond.
struct Dots {
    path: PathBuilder,
    any: bool,
}

impl Dots {
    fn new() -> Self {
        // Where two dots lie over each other both are filled, not neither.
        let whole = FillOptions {
            fill_rule: FillRule::NonZero,
        };
        Self {
            path: PathBuilder::fill().with_style(PathStyle::Fill(whole)),
            any: false,
        }
    }

    /// Adds a dot of `radius` at `center`: four curves, less than a hundredth of the radius off a circle.
    fn add(&mut self, center: Point<Pixels>, radius: f32) {
        /// Where the curves' control points stand, so that each meets the circle in its middle too.
        const REACH: f32 = 0.914_213_6;
        let at = |x: f32, y: f32| point(center.x + px(x * radius), center.y + px(y * radius));
        self.path.move_to(at(1., 0.));
        for (x, y) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)] {
            // Each quarter ends on the axis the one after it starts from.
            let end = if x * y > 0. { at(0., y) } else { at(x, 0.) };
            self.path.curve_to(end, at(x * REACH, y * REACH));
        }
        self.path.close();
        self.any = true;
    }

    /// Paints them in `color`, if there are any.
    fn paint(self, color: Hsla, window: &mut Window) {
        if self.any
            && let Ok(path) = self.path.build()
        {
            window.paint_path(path, color);
        }
    }
}

impl Room {
    fn has(self, a: i16, b: i16) -> bool {
        (self.columns.0..=self.columns.1).contains(&a) && (self.rows.0..=self.rows.1).contains(&b)
    }

    /// Paints `ground` over it, so the field does not show behind what is read there.
    pub(super) fn clear(self, lattice: Lattice, ground: Hsla, window: &mut Window) {
        window.paint_quad(fill(self.bounds(lattice), ground));
    }
}

/// The box of the screen in `cell`.
fn screen_box(lattice: Lattice, cell: Cell) -> Bounds<Pixels> {
    let (left, top) = in_cell(cell, 4. - ROUND, 5. - ROUND);
    lattice.between((left, top), (left + WIDTH, top + HEIGHT))
}

/// The lattice of the screen drawn in `bounds`, its box, counted from its cell's top left.
pub(super) fn lattice_of(bounds: Bounds<Pixels>) -> Lattice {
    let half = f32::from(bounds.size.width) / WIDTH;
    let zero = point(
        bounds.origin.x - px((4. - ROUND) * half),
        bounds.origin.y - px((5. - ROUND) * half),
    );
    Lattice::within(zero, half)
}

/// Which dots of a screen are lit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Lit {
    /// All of them: the thing is there.
    All,
    /// Lines of them at 45 degrees, as hatching: it is away.
    Hatching,
    /// Those at the edge: a place.
    Edge,
    /// Every other one of those at the edge: it waits.
    BrokenEdge,
    /// Every other one at the edge and a cross in the middle: the place refuses.
    Crossed,
}

impl Lit {
    fn has(self, a: i16, b: i16) -> bool {
        let there =
            (a + b) % 2 == 0 && COLUMNS.contains(&a) && ROWS.contains(&b) && a - b <= CORNER;
        let edge = a == *COLUMNS.start()
            || a == *COLUMNS.end()
            || b == *ROWS.start()
            || b == *ROWS.end()
            || a - b == CORNER;
        // Two dots thick, so that its middle is the screen's, which no dot stands on.
        let cross = (a - 16).abs() <= 5 && ((a - b - 3).abs() <= 1 || (a + b - 29).abs() <= 1);
        there
            && match self {
                Self::All => true,
                Self::Hatching => (a + b) % 6 == 0,
                Self::Edge => edge,
                Self::BrokenEdge => edge && (a + b) % 4 == 0,
                Self::Crossed => cross || (edge && (a + b) % 4 == 0),
            }
    }
}

/// The room a screen keeps clear for its name, drawn in `bounds`.
pub(super) fn room_for_name(lattice: Lattice, bounds: Bounds<Pixels>) -> Room {
    let half = lattice.half();
    let (first, last) = (lattice.at(4. + KEPT, 0.).x, lattice.at(28. - KEPT, 0.).x);
    let clear = |free: Pixels| (f32::from(free) / half).clamp(CLEAR_LEAST, CLEAR.0);
    let (left, right) = (clear(bounds.left() - first), clear(last - bounds.right()));
    let widened = Bounds::from_corners(
        point(bounds.left() - px(left * half), bounds.top()),
        point(bounds.right() + px(right * half), bounds.bottom()),
    );
    Room::of(lattice, widened, (0., CLEAR.1))
}

/// A screen of dots: which are lit, how large they are and in what colour.
#[derive(Clone, Copy, Debug)]
pub(super) struct Screen {
    pub(super) lit: Lit,
    pub(super) dot: Dot,
    pub(super) color: Hsla,
    pub(super) foot: bool,
    /// Where on it, as a share of it each way, the dots swell toward: where the pointer is.
    pub(super) swell: Option<Point<f32>>,
}

impl Screen {
    /// Its dots but for those in `clear`, by where they stand in its cell.
    fn dots(self, clear: &[Room]) -> impl Iterator<Item = (i16, i16)> {
        let screen = ROWS.flat_map(|b| COLUMNS.map(move |a| (a, b)));
        screen
            .filter(move |&(a, b)| self.lit.has(a, b))
            .chain(FOOT.into_iter().filter(move |_| self.foot))
            .filter(|&(a, b)| !clear.iter().any(|room| room.has(a, b)))
    }

    /// The radius of the dot at `(a, b)`, in half steps.
    fn radius(self, a: i16, b: i16) -> f32 {
        let radius = self.dot.share() / 2.;
        self.swell.map_or(radius, |at| {
            let (x, y) = spot(at);
            let far = (f32::from(a) - x).hypot(f32::from(b) - y);
            let near = (1. - far / SWELL).max(0.);
            radius + (Dot::Swollen.share() / 2. - radius) * near
        })
    }

    /// Paints it on `lattice`, its cell's, but for the dots in `clear`.
    pub(super) fn paint(self, lattice: Lattice, clear: &[Room], window: &mut Window) {
        let mut dots = Dots::new();
        for (a, b) in self.dots(clear) {
            dots.add(
                lattice.at(f32::from(a), f32::from(b)),
                self.radius(a, b) * lattice.half(),
            );
        }
        dots.paint(self.color, window);
    }
}

/// Where `at`, a share of a screen each way, stands in its cell: from its first dot to its last.
fn spot(at: Point<f32>) -> (f32, f32) {
    (4. + at.x.clamp(0., 1.) * 24., 5. + at.y.clamp(0., 1.) * 16.)
}

/// Paints the pointer at `at`, a share of the screen on `lattice`: a dot of `ink` with the ground round it.
pub(super) fn paint_pointer(
    lattice: Lattice,
    at: Point<f32>,
    ink: Hsla,
    ground: Hsla,
    window: &mut Window,
) {
    let (a, b) = spot(at);
    paint_pointer_at(lattice.at(a, b), ink, ground, window);
}

/// Paints the pointer in the window at `center`.
pub(super) fn paint_pointer_at(
    center: Point<Pixels>,
    ink: Hsla,
    ground: Hsla,
    window: &mut Window,
) {
    for (radius, color) in [(POINTER + POINTER_GAP, ground), (POINTER, ink)] {
        if let Some(path) = circle(center, radius, PathBuilder::fill()) {
            window.paint_path(path, color);
        }
    }
}

/// Paints the brackets round the screen drawn in `bounds`: four corners of two bars each.
pub(super) fn paint_brackets(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let half = lattice_of(bounds).half();
    let (arm, line) = (px(BRACKETS_ARM * half), px(Stroke::Mark.px()));
    let round = bounds.dilate(px(BRACKETS_OUT * half));
    let (left, right) = (round.left(), round.right());
    let (top, bottom) = (round.top(), round.bottom());
    for (x, y) in [
        (left, top),
        (right - arm, top),
        (right - arm, bottom - line),
        (left, bottom - line),
    ] {
        window.paint_quad(fill(Bounds::new(point(x, y), size(arm, line)), color));
    }
    for (x, y) in [
        (left, top),
        (right - line, top),
        (right - line, bottom - arm),
        (left, bottom - arm),
    ] {
        window.paint_quad(fill(Bounds::new(point(x, y), size(line, arm)), color));
    }
}

/// Paints the wall on `side` of the screen on `lattice`, which has a `foot` or none: a bar as long as the side.
pub(super) fn paint_wall(
    lattice: Lattice,
    side: Placement,
    foot: bool,
    color: Hsla,
    window: &mut Window,
) {
    let reach = Dot::Lit.share() / 2.;
    let (left, right) = (4. - reach, 28. + reach);
    let (top, bottom) = (5. - reach, 21. + reach);
    let under = if foot { 24. } else { 21. };
    let (from, to) = match side {
        Placement::Left => ((4. - WALL_OUT, top), (4. - WALL_OUT, bottom)),
        Placement::Right => ((28. + WALL_OUT, top), (28. + WALL_OUT, bottom)),
        Placement::Top => ((left, 5. - WALL_OUT), (right, 5. - WALL_OUT)),
        Placement::Bottom => ((left, under + WALL_OUT), (right, under + WALL_OUT)),
    };
    let half = px(Stroke::Wall.px() / 2.);
    let bar = lattice.between(from, to);
    let bar = match side {
        Placement::Left | Placement::Right => Bounds::from_corners(
            point(bar.left() - half, bar.top()),
            point(bar.right() + half, bar.bottom()),
        ),
        Placement::Top | Placement::Bottom => Bounds::from_corners(
            point(bar.left(), bar.top() - half),
            point(bar.right(), bar.bottom() + half),
        ),
    };
    window.paint_quad(fill(bar, color));
}

/// Paints a crosshair in the middle of the screen on `lattice`.
pub(super) fn paint_crosshair(lattice: Lattice, color: Hsla, window: &mut Window) {
    let line = || PathBuilder::stroke(px(Stroke::Mark.px()));
    let middle = lattice.at(16., 13.);
    if let Some(ring) = circle(middle, CROSSHAIR * lattice.half(), line()) {
        window.paint_path(ring, color);
    }
    for (x, y) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
        let on = |far: f32| lattice.at(16. + x * far, 13. + y * far);
        super::join::stroke(window, [on(TICKS.0), on(TICKS.1)], line(), color);
    }
}

/// A join on the lattice: from the screen in `from` to the one at its right or under it, whose own is on a `foot` or not.
#[derive(Clone, Copy, Debug)]
pub(super) struct Way {
    pub(super) from: Cell,
    pub(super) toward: Axis,
    pub(super) foot: bool,
}

impl Way {
    /// Its two ends, off the dots it runs between by less than a wall is, which it does not reach past.
    fn ends(self) -> [(f32, f32); 2] {
        match self.toward {
            Axis::Horizontal => [
                in_cell(self.from, 28. + JOIN_OFF, 13.),
                in_cell(self.from, ACROSS + 4. - JOIN_OFF, 13.),
            ],
            Axis::Vertical => {
                let foot = if self.foot { 24. } else { 21. };
                [
                    in_cell(self.from, 16., foot + JOIN_OFF),
                    in_cell(self.from, 16., DOWN + 5. - JOIN_OFF),
                ]
            }
        }
    }

    fn middle(self, lattice: Lattice) -> Point<Pixels> {
        let [(a, b), (c, d)] = self.ends();
        lattice.at(f32::midpoint(a, c), f32::midpoint(b, d))
    }

    /// Paints it: a solid line with a dot in its ring in `color` while it is `live`, dashed while it is down.
    pub(super) fn paint(
        self,
        lattice: Lattice,
        live: bool,
        color: Hsla,
        ground: Hsla,
        window: &mut Window,
    ) {
        let pen = |dash: [f32; 2]| {
            let pen = PathBuilder::stroke(px(Stroke::Mark.px()));
            if live {
                pen
            } else {
                pen.dash_array(&dash.map(px))
            }
        };
        let [from, to] = self.ends().map(|(a, b)| lattice.at(a, b));
        super::join::stroke(window, [from, to], pen(DOWN_DASH), color);
        let (middle, ring) = (self.middle(lattice), RING * lattice.half());
        let dot = live.then(|| (RING_DOT * lattice.half(), PathBuilder::fill(), color));
        let rings = [
            (ring, PathBuilder::fill(), ground),
            (ring, pen(DOWN_RING_DASH), color),
        ];
        for (radius, builder, color) in rings.into_iter().chain(dot) {
            if let Some(path) = circle(middle, radius, builder) {
                window.paint_path(path, color);
            }
        }
    }
}

/// The joins of a board in dots: where each runs, whether it is live, and what it says.
pub(super) type Joins = Vec<(Way, bool, Option<AnyElement>)>;

/// What a board or a shelf holds on its lattice: the field, the joins with each one's words by its ring, and each screen
/// in the box of its cell. It fills its parent, which is `relative`.
pub(super) struct OnLattice {
    grid: Grid,
    theme: Theme,
    joins: Joins,
    screens: Vec<Standing>,
    half: HalfStep,
}

/// A screen in its cell, under the words of the joins or over them.
struct Standing {
    cell: Cell,
    screen: AnyElement,
    over: bool,
}

impl OnLattice {
    pub(super) fn new(grid: Grid, theme: &Theme) -> Self {
        Self {
            grid,
            theme: *theme,
            joins: Vec::new(),
            screens: Vec::new(),
            half: HalfStep::default(),
        }
    }

    /// How large its half step is, known once its screens are laid out.
    pub(super) fn half(&self) -> HalfStep {
        Rc::clone(&self.half)
    }

    /// Runs `joins` under the screens.
    pub(super) fn joins(mut self, joins: Joins) -> Self {
        self.joins = joins;
        self
    }

    /// Stands `screen` in `cell`, over the ones before it: `over` the words of the joins too, as what the pointer
    /// carries is, or under them, so that they are read where the board is small and its screens are close.
    pub(super) fn screen(mut self, cell: Cell, screen: impl IntoElement, over: bool) -> Self {
        self.screens.push(Standing {
            cell,
            screen: screen.into_any_element(),
            over,
        });
        self
    }
}

impl gpui::Element for OnLattice {
    type RequestLayoutState = ();
    /// The lattice, and where each join's words stand on it.
    type PrepaintState = (Lattice, Vec<Bounds<Pixels>>);

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let full = relative(1.).into();
        let style = Style {
            position: Position::Absolute,
            inset: gpui::Edges {
                top: px(0.).into(),
                left: px(0.).into(),
                ..gpui::Edges::auto()
            },
            size: size(full, full),
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let lattice = self.grid.lattice(bounds, window.scale_factor());
        self.half.set(lattice.half());
        let words = self
            .joins
            .iter_mut()
            .filter_map(|(way, _, words)| Some((way, words.as_mut()?)))
            .map(|(way, words)| {
                let room = words.layout_as_root(gpui::AvailableSpace::min_size(), window, cx);
                let (middle, ring) = (way.middle(lattice), px(RING * lattice.half()));
                let at = match way.toward {
                    Axis::Horizontal => point(
                        middle.x - room.width / 2.,
                        middle.y - ring - px(WORDS_OVER) - room.height,
                    ),
                    Axis::Vertical => point(
                        middle.x + ring + px(WORDS_BESIDE),
                        middle.y - room.height / 2.,
                    ),
                };
                words.prepaint_at(at, window, cx);
                Bounds::new(at, room)
            })
            .collect();
        for standing in &mut self.screens {
            let place = screen_box(lattice, standing.cell);
            standing
                .screen
                .prepaint_as_root(place.origin, place.size.into(), window, cx);
        }
        (lattice, words)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        (lattice, places): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (ink, muted, ground) = (self.theme.ink(), self.theme.muted(), self.theme.ground());
        paint_field(*lattice, bounds, self.theme.field(), window, cx);
        for (way, live, _) in &self.joins {
            way.paint(
                *lattice,
                *live,
                if *live { ink } else { muted },
                ground,
                window,
            );
        }
        for standing in self.screens.iter_mut().filter(|one| !one.over) {
            standing.screen.paint(window, cx);
        }
        for place in places {
            Room::of(*lattice, *place, CLEAR_WORDS).clear(*lattice, ground, window);
        }
        for words in self
            .joins
            .iter_mut()
            .filter_map(|(_, _, words)| words.as_mut())
        {
            words.paint(window, cx);
        }
        for standing in self.screens.iter_mut().filter(|one| one.over) {
            standing.screen.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    #[test]
    fn a_dot_is_a_circle_to_the_eye() {
        // The middle of a quarter, and a point a quarter of the way along it.
        const REACH: f32 = 0.914_213_6;
        for t in [0.25_f32, 0.5, 0.75] {
            let curve = |from: f32, to: f32| {
                (1. - t).powi(2) * from + 2. * t * (1. - t) * REACH + t.powi(2) * to
            };
            let far = curve(1., 0.).hypot(curve(0., 1.));
            assert!(
                (far - 1.).abs() < 0.01,
                "at {t} it is {far} from the middle"
            );
        }
    }

    use super::*;

    /// A cell as it is lit, a letter for each half step: `@` a lit dot, `.` one of the field, a space where none stands.
    fn picture(lit: Lit, foot: bool, clear: &[Room]) -> String {
        let screen = Screen {
            lit,
            dot: Dot::Lit,
            color: gpui::black(),
            foot,
            swell: None,
        };
        let lights: Vec<_> = screen.dots(clear).collect();
        let mut picture = String::new();
        for b in 3..26 {
            let line: String = (2..31)
                .map(|a| {
                    if lights.contains(&(a, b)) {
                        '@'
                    } else if (a + b) % 2 == 0 && !clear.iter().any(|room| room.has(a, b)) {
                        '.'
                    } else {
                        ' '
                    }
                })
                .collect();
            writeln!(picture, "{}", line.trim_end()).expect("a string takes what is written");
        }
        picture
    }

    /// The room of a name 49 by 24 pixels at 6.09 to a half step, in the middle of its screen.
    const NAME: Room = Room {
        columns: (10, 22),
        rows: (11, 15),
    };

    /// The homepage draws its screens from this snapshot (`site/src/lib/Dots.svelte`), by the line over each.
    #[test]
    fn each_state_is_told_by_which_dots_are_lit() {
        insta::assert_snapshot!(
            "dots",
            format!(
                "there\n{}\naway\n{}\nwaits\n{}\nnew\n{}\na free cell\n{}\na cell that refuses\n{}",
                picture(Lit::All, true, &[NAME]),
                picture(Lit::Hatching, true, &[NAME]),
                picture(Lit::BrokenEdge, true, &[NAME]),
                picture(Lit::Edge, true, &[NAME]),
                picture(Lit::Edge, false, &[]),
                picture(Lit::Crossed, false, &[]),
            )
        );
    }

    #[test]
    fn in_a_large_window_the_field_goes_on_round_the_cells() {
        let grid = Grid {
            columns: 4,
            rows: 3,
        };
        let board = Bounds::new(point(px(0.), px(0.)), size(px(2000.), px(1200.)));
        let lattice = grid.lattice(board, 1.);
        assert_eq!(lattice.half(), LARGEST);
        // As much of it at one side as at the other.
        assert_eq!(lattice.at(0., 0.), point(px(360.), px(180.)));
        assert_eq!(
            lattice.at(4. * ACROSS, 3. * DOWN),
            point(px(1640.), px(1020.))
        );
        // Off the cells the pointer is in the nearest.
        let nearest = |x, y| grid.cell_on(lattice, point(px(x), px(y)));
        assert_eq!(nearest(10., 600.), Cell::new(0, 1));
        assert_eq!(nearest(1990., 1190.), Cell::new(3, 2));
    }

    #[test]
    fn a_name_keeps_its_room_clear() {
        let lattice = Lattice::within(point(px(0.), px(0.)), 6.);
        let middle = lattice.at(16., 13.);
        let name = |width: f32| Bounds::centered_at(middle, size(px(width), px(24.)));
        assert_eq!(room_for_name(lattice, name(48.)), NAME);
        // A long one takes less room, and leaves the last dot of each row while it can.
        assert_eq!(room_for_name(lattice, name(90.)).columns, (6, 26));
        assert_eq!(room_for_name(lattice, name(118.)).columns, (6, 26));
        let longest = name(super::NAME * WIDTH * lattice.half());
        assert_eq!(room_for_name(lattice, longest).columns, (5, 27));
    }

    #[test]
    fn the_dots_run_together_under_the_pointer_and_keep_their_size_far_from_it() {
        let screen = Screen {
            lit: Lit::All,
            dot: Dot::Lit,
            color: gpui::black(),
            foot: true,
            swell: Some(point(0., 1.)),
        };
        assert!((screen.radius(4, 21) - 1.).abs() < 1e-6);
        assert!((screen.radius(28, 6) - 0.4).abs() < 1e-6);
        let near = screen.radius(8, 18);
        assert!(near > 0.4 && near < 1., "{near}");
    }

    #[test]
    fn a_board_stands_in_the_middle_of_its_room_and_every_place_in_it_is_in_a_cell() {
        let grid = Grid {
            columns: 3,
            rows: 2,
        };
        let board = Bounds::new(point(px(10.), px(20.)), size(px(600.), px(500.)));
        let lattice = grid.lattice(board, 2.);
        // 600 / 96 is 6.25, which is 12 of the screen's pixels and a half: 6.
        assert!((lattice.half() - 6.).abs() < 1e-6);
        let first = lattice.at(0., 0.);
        assert_eq!((first.x, first.y), (px(22.), px(102.)));
        let at = |x: f32, y: f32| grid.cell_on(lattice, point(px(x), px(y)));
        assert_eq!(at(10., 20.), Cell::new(0, 0));
        assert_eq!(at(22. + 192. + 1., 102.), Cell::new(1, 0));
        assert_eq!(at(609., 519.), Cell::new(2, 1));
        // The box of a screen is 25 half steps by 17, on whole pixels.
        let place = screen_box(lattice, Cell::new(1, 1));
        assert_eq!(place.size, size(px(150.), px(102.)));
        assert_eq!(lattice_of(place).at(0., 0.), lattice.at(ACROSS, DOWN));
    }
}
