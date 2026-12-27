//! The lines of a board: between its cells, and between the pieces that are joined.

use gpui::{
    App, Axis, Bounds, ContentMask, Div, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, PathBuilder, Pixels, Point, SharedString, Size, Styled as _, Window,
    canvas, div, point, px, relative, size,
};

use super::dots::Way;
use super::{Cell, Grid, MARGIN_SIDE};
use crate::a11y::static_text;
use crate::draw::{FAINT_RING, circle};
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{Theme, Tone};

/// The dashes between two cells: 3px drawn, 5px skipped, and how much of the hair they keep.
const CELL_DASH: [f32; 2] = [3., 5.];
const CELL_LINE: f32 = 0.7;
/// How far a cross reaches from where the cells meet.
const CROSS_ARM: f32 = 4.;

/// The plate of a piece as a join sees it: its side margin and its width are shares of the cell's width, its top and its
/// height of the cell's height.
const PLATE_WIDTH: f32 = 1. - 2. * MARGIN_SIDE;
const PLATE_TOP: f32 = 0.14;
const PLATE_HEIGHT: f32 = 0.6;

/// The ring in the middle of a join, and the dot in a live one.
const RING_RADIUS: f32 = 7.5;
const DOT_RADIUS: f32 = 2.5;
/// The dashes of a join that is down, and of its ring: drawn and skipped alike.
const DOWN_DASH: [f32; 2] = [3., 3.];
const DOWN_RING_DASH: [f32; 2] = [2., 2.];

/// How far over the ring the words of a join across stand, and how far beside it those of a join down.
const WORDS_LIFT: f32 = 10.;
const WORDS_BESIDE: f32 = 14.;

/// The line between two neighbours of a [`Board`](super::Board), with a ring in its middle: live, a solid line with a
/// dot in the ring, or down, dashed and faint. It may carry a word, such as how long the way takes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Join {
    from: Cell,
    toward: Axis,
    live: bool,
    words: Option<SharedString>,
}

impl Join {
    /// The live join from the piece in `from` to the one at its right.
    pub fn right(from: Cell) -> Self {
        Self {
            from,
            toward: Axis::Horizontal,
            live: true,
            words: None,
        }
    }

    /// The live join from the piece in `from` to the one under it.
    pub fn below(from: Cell) -> Self {
        Self {
            toward: Axis::Vertical,
            ..Self::right(from)
        }
    }

    /// Whether both its ends are there: it is live unless told.
    #[must_use]
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    /// What stands by its ring while it is live: over the ring of a join across, at the right of one down.
    #[must_use]
    pub fn words(mut self, words: impl Into<SharedString>) -> Self {
        self.words = Some(words.into());
        self
    }

    pub(super) fn from(&self) -> Cell {
        self.from
    }

    pub(super) fn is_live(&self) -> bool {
        self.live
    }

    /// Where it runs on a board in dots, from a piece on a `foot` or without one.
    pub(super) fn way(&self, foot: bool) -> Way {
        Way {
            from: self.from,
            toward: self.toward,
            foot,
        }
    }

    /// What it says while it is live, in `tone`, as an element of its own.
    pub(super) fn said(
        &self,
        board: &ElementId,
        tone: Tone,
        theme: &Theme,
    ) -> Option<impl IntoElement + use<>> {
        let words = self.words.clone().filter(|_| self.live)?;
        let toward = match self.toward {
            Axis::Horizontal => "right",
            Axis::Vertical => "below",
        };
        let key = format!(
            "{board}-join-{}-{}-{toward}",
            self.from.column(),
            self.from.row()
        );
        let selector = key.clone();
        Some(static_text(
            ElementId::Name(key.into()),
            words.clone(),
            div()
                .debug_selector(move || selector)
                .whitespace_nowrap()
                .step(Step::Mono)
                .tone(tone, theme)
                .child(words),
        ))
    }

    /// Its words, placed by shares of the board, since how large the board is, is known only when it is drawn.
    pub(super) fn words_over(
        &self,
        board: &ElementId,
        grid: Grid,
        drop: f32,
        theme: &Theme,
    ) -> Option<Div> {
        let words = self.said(board, Tone::Muted, theme)?;
        let Middle { share, offset } = self.middle(grid, drop);
        let line = Step::Mono.line_height();
        let placed = div().absolute().top(relative(share.y));
        Some(match self.toward {
            // As wide as the board and moved so that its middle is the ring's, it centres the words on the ring.
            Axis::Horizontal => placed
                .left(relative(share.x - 0.5))
                .ml(px(offset.x))
                .mt(px(offset.y - WORDS_LIFT - line))
                .w_full()
                .flex()
                .justify_center()
                .child(words),
            Axis::Vertical => placed
                .left(relative(share.x))
                .ml(px(offset.x + WORDS_BESIDE))
                .mt(px(offset.y - line / 2.))
                .child(words),
        })
    }

    /// Where it runs on a board whose cells are `cell` large, from the first plate to the second. Across, it goes from
    /// edge to edge at the middle of their height; down, from `drop` under the upper one to the top of the lower.
    fn ends(&self, cell: Size<f32>, drop: f32) -> [Point<f32>; 2] {
        let (column, row) = (f32::from(self.from.column()), f32::from(self.from.row()));
        let left = (column + MARGIN_SIDE) * cell.width;
        let top = (row + PLATE_TOP) * cell.height;
        let (width, height) = (PLATE_WIDTH * cell.width, PLATE_HEIGHT * cell.height);
        match self.toward {
            Axis::Horizontal => {
                let y = top + height / 2.;
                [point(left + width, y), point(left + cell.width, y)]
            }
            Axis::Vertical => {
                let x = left + width / 2.;
                [point(x, top + height + drop), point(x, top + cell.height)]
            }
        }
    }

    /// The middle of the join as a share of the board and some pixels. Its ends grow in step with the cell but for the
    /// drop, so the middle at a cell of no size is the pixels, and the step from there to a cell of one pixel is the share
    /// of a cell.
    fn middle(&self, grid: Grid, drop: f32) -> Middle {
        let at = |cell| middle_of(self.ends(cell, drop));
        let offset = at(size(0., 0.));
        let one = at(size(1., 1.));
        Middle {
            share: point(
                (one.x - offset.x) / f32::from(grid.columns),
                (one.y - offset.y) / f32::from(grid.rows),
            ),
            offset,
        }
    }

    fn paint(
        &self,
        window: &mut Window,
        theme: &Theme,
        cell: Size<f32>,
        origin: Point<Pixels>,
        drop: f32,
    ) {
        let ends = self.ends(cell, drop);
        let on_board = |at: Point<f32>| point(origin.x + px(at.x), origin.y + px(at.y));
        let middle = on_board(middle_of(ends));
        let thin = || PathBuilder::stroke(px(1.));
        let (color, line, ring) = if self.live {
            (theme.signal(), thin(), thin())
        } else {
            (
                theme.muted().opacity(FAINT_RING),
                thin().dash_array(&DOWN_DASH.map(px)),
                thin().dash_array(&DOWN_RING_DASH.map(px)),
            )
        };
        stroke(window, ends.map(on_board), line, color);
        let dot = self.live.then(|| (DOT_RADIUS, PathBuilder::fill(), color));
        let rings = [
            (RING_RADIUS, PathBuilder::fill(), theme.panel2()),
            (RING_RADIUS, ring, color),
        ];
        for (radius, builder, color) in rings.into_iter().chain(dot) {
            if let Some(path) = circle(middle, radius, builder) {
                window.paint_path(path, color);
            }
        }
    }
}

struct Middle {
    share: Point<f32>,
    offset: Point<f32>,
}

fn middle_of([start, end]: [Point<f32>; 2]) -> Point<f32> {
    point(f32::midpoint(start.x, end.x), f32::midpoint(start.y, end.y))
}

/// The dashed lines between the cells, a cross where they meet, at the edge too, and over them each join with how far
/// under its upper plate it starts. It fills the board inside its line.
pub(super) fn lines(
    grid: Grid,
    joins: Vec<(Join, f32)>,
    theme: &Theme,
) -> impl IntoElement + use<> {
    let theme = *theme;
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let cell = size(
                width / f32::from(grid.columns),
                height / f32::from(grid.rows),
            );
            let at = |x: f32, y: f32| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
            let dashed = || PathBuilder::stroke(px(1.)).dash_array(&CELL_DASH.map(px));
            let faint = theme.hair().opacity(CELL_LINE);
            for column in 1..grid.columns {
                let x = f32::from(column) * cell.width;
                stroke(window, [at(x, 0.), at(x, height)], dashed(), faint);
            }
            for row in 1..grid.rows {
                let y = f32::from(row) * cell.height;
                stroke(window, [at(0., y), at(width, y)], dashed(), faint);
            }
            // A cross on the edge is cut in half, one at a corner in four, by the board's inside.
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                for column in 0..=grid.columns {
                    for row in 0..=grid.rows {
                        let x = f32::from(column) * cell.width;
                        let y = f32::from(row) * cell.height;
                        for ends in [
                            [at(x - CROSS_ARM, y), at(x + CROSS_ARM, y)],
                            [at(x, y - CROSS_ARM), at(x, y + CROSS_ARM)],
                        ] {
                            stroke(window, ends, PathBuilder::stroke(px(1.)), theme.hair());
                        }
                    }
                }
            });
            for (join, drop) in &joins {
                join.paint(window, &theme, cell, bounds.origin, *drop);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// One line from the first point to the second.
pub(super) fn stroke(
    window: &mut Window,
    [from, to]: [Point<Pixels>; 2],
    mut line: PathBuilder,
    color: Hsla,
) {
    line.move_to(from);
    line.line_to(to);
    if let Ok(path) = line.build() {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cell of a board 914px wide with five columns and three rows.
    const CELL: Size<f32> = Size {
        width: 182.4,
        height: 409. / 3.,
    };

    fn near(actual: Point<f32>, x: f32, y: f32) {
        assert!(
            (actual.x - x).abs() <= 0.01 && (actual.y - y).abs() <= 0.01,
            "{actual:?} is not ({x}, {y})"
        );
    }

    #[test]
    fn a_join_across_runs_from_plate_to_plate() {
        let [start, end] = Join::right(Cell::new(2, 1)).ends(CELL, 9.);

        near(start, 527.14, 196.32);
        near(end, 567.26, 196.32);
    }

    #[test]
    fn a_join_down_starts_under_the_stand() {
        let [start, end] = Join::below(Cell::new(2, 1)).ends(CELL, 9.);

        near(start, 2.5 * CELL.width, 1.74 * CELL.height + 9.);
        near(end, 2.5 * CELL.width, 2.14 * CELL.height);
    }

    #[test]
    fn the_middle_is_the_same_by_shares_as_by_pixels() {
        let grid = Grid {
            columns: 5,
            rows: 3,
        };
        for join in [Join::right(Cell::new(2, 1)), Join::below(Cell::new(0, 0))] {
            let Middle { share, offset } = join.middle(grid, 9.);
            let middle = middle_of(join.ends(CELL, 9.));

            near(
                middle,
                share.x * 5. * CELL.width + offset.x,
                share.y * 3. * CELL.height + offset.y,
            );
        }
    }
}
