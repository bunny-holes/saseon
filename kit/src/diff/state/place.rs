// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Adapted from the GPUI Kit development tree at 1de8faf7, crates/component/src/diff/state/place.rs.
// Changed by saseon: avoid an underflow if a line has no preceding row.

//! The place that a reader is at, across a replacement of the files.

use gpui::{Context, ListOffset, Pixels, SharedString, point, px};

use super::{DiffState, DisplayRow};
use crate::diff::{DiffLinePosition, DiffSide};

/// How many lines, the one at the top and those after it, tell one place from
/// another by their text.
const LINES_COMPARED: usize = 5;

/// Where the viewport of a [`DiffState`] is, to come back to after the files
/// were replaced. [`DiffState::place`] gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct DiffPlace {
    path: SharedString,
    row: PlaceRow,
    /// How much of the row is above the viewport.
    offset: Pixels,
    /// How far the lines are scrolled to the side.
    side_offset: Pixels,
}

/// The row at the top of the viewport.
#[derive(Clone, Debug, PartialEq)]
enum PlaceRow {
    Header,
    Notice,
    /// The heading of a hunk or of a side of a conflict, above the line.
    Heading(PlaceLine),
    /// A fold whose first hidden line is the line.
    Fold(PlaceLine),
    Code(PlaceLine),
}

/// A source line, by all that can tell it from others in a newer revision.
#[derive(Clone, Debug, PartialEq)]
struct PlaceLine {
    side: DiffSide,
    number: usize,
    /// The number of its counterpart on the other side.
    other: Option<usize>,
    /// Its text, and that of the lines after it.
    texts: Vec<SharedString>,
}

impl DiffState {
    /// Where the viewport is, for [`Self::return_to_place`] once the files were
    /// replaced. `None` before the first layout, and without files.
    pub fn place(&self) -> Option<DiffPlace> {
        if self.viewport.height <= px(0.) {
            return None;
        }
        let top = self.list.logical_scroll_top();
        // A stale offset can sit past the rows, as after files that went away.
        let ix = top.item_ix.min(self.rows.len().checked_sub(1)?);
        let row = &self.rows[ix];
        let file = row.file();
        let line = || {
            let mut rows = self.rows[ix..].iter().take_while(|row| row.file() == file);
            let (side, line) = rows.find_map(|row| self.first_line(row))?;
            Some(self.place_line(file, side, line))
        };
        let row = match row {
            DisplayRow::File(_) => PlaceRow::Header,
            DisplayRow::Notice(_) => PlaceRow::Notice,
            DisplayRow::Hunk { .. } | DisplayRow::Conflict { .. } => {
                line().map_or(PlaceRow::Header, PlaceRow::Heading)
            }
            DisplayRow::Fold { .. } => PlaceRow::Fold(line()?),
            DisplayRow::Code { .. } => PlaceRow::Code(line()?),
        };
        Some(DiffPlace {
            path: self.files[file].path().clone(),
            row,
            offset: if ix == top.item_ix {
                top.offset_in_item
            } else {
                px(0.)
            },
            side_offset: self.horizontal_scroll.offset().x,
        })
    }

    /// Scrolls back to `place`, so that its line is at the height it was at.
    ///
    /// A line that got another number, because lines above it came or went, is
    /// found by its text. For one that has gone the closest line of the file
    /// takes its place, and for a collapsed file its header. Without the file
    /// this does nothing and returns `false`.
    ///
    /// Unlike [`Self::scroll_to_line`], it does not make room for the pinned
    /// header, so that the rows stay where they are however often the files are
    /// replaced.
    pub fn return_to_place(&mut self, place: &DiffPlace, cx: &mut Context<Self>) -> bool {
        let Some(file) = self.file_ix(&place.path) else {
            return false;
        };
        let line = match &place.row {
            _ if self.is_file_collapsed(&place.path) => None,
            PlaceRow::Header | PlaceRow::Notice => None,
            PlaceRow::Heading(line) | PlaceRow::Fold(line) | PlaceRow::Code(line) => {
                self.line_like(file, line)
            }
        };
        // Reading the files again folds what the reader had unfolded.
        let row = line.and_then(|line| match &place.row {
            PlaceRow::Code(_) => self.expand_line(&line),
            _ => self.source_row(&line),
        });
        let header = self.header_rows[file];
        let is_there = |ix: usize, is: fn(&DisplayRow) -> bool| {
            (self.rows.get(ix)).is_some_and(|row| row.file() == file && is(row))
        };
        let (item_ix, offset_in_item) = match (&place.row, row) {
            (PlaceRow::Header, _) => (header, place.offset),
            (PlaceRow::Notice, _)
                if is_there(header + 1, |row| matches!(row, DisplayRow::Notice(_))) =>
            {
                (header + 1, place.offset)
            }
            (PlaceRow::Heading(_), Some(row)) => {
                let is_heading = |row: &DisplayRow| {
                    matches!(row, DisplayRow::Hunk { .. } | DisplayRow::Conflict { .. })
                };
                if row > 0 && is_there(row - 1, is_heading) {
                    (row - 1, place.offset)
                } else {
                    (row, px(0.))
                }
            }
            (_, Some(row)) => (row, place.offset),
            (_, None) => (header, px(0.)),
        };
        self.list.scroll_to(ListOffset {
            item_ix,
            offset_in_item,
        });
        self.horizontal_scroll
            .set_offset(point(place.side_offset, px(0.)));
        cx.notify();
        true
    }

    /// The first source line of a row that shows or hides some.
    fn first_line(&self, row: &DisplayRow) -> Option<(DiffSide, usize)> {
        let (original, modified) = match row {
            DisplayRow::Code {
                original, modified, ..
            } => (*original, *modified),
            DisplayRow::Fold { file, pairs } => {
                let pair = self.files[*file].pairs().get(pairs.start)?;
                (pair.original(), pair.modified())
            }
            _ => return None,
        };
        (modified.map(|ix| (DiffSide::Modified, ix)))
            .or_else(|| original.map(|ix| (DiffSide::Original, ix)))
    }

    fn place_line(&self, file: usize, side: DiffSide, ix: usize) -> PlaceLine {
        let document = &self.files[file];
        let lines = &document.lines(side)[ix..];
        PlaceLine {
            side,
            number: lines[0].line_number(),
            other: (lines[0].counterpart()).map(|ix| document.line_number(side.other(), ix)),
            texts: (lines.iter().take(LINES_COMPARED))
                .map(|line| line.text().clone())
                .collect(),
        }
    }

    /// The line of the file that is `line` now, or else the closest one.
    fn line_like(&self, file: usize, line: &PlaceLine) -> Option<DiffLinePosition> {
        let document = &self.files[file];
        let lines = document.lines(line.side);
        let others = document.lines(line.side.other());
        let (ix, _) = lines.iter().enumerate().min_by_key(|(ix, source)| {
            // Lines that came or went above it on one side leave its number on
            // the other side alone.
            let away = source.line_number().abs_diff(line.number);
            let away = match (source.counterpart(), line.other) {
                (Some(ix), Some(number)) => away.min(others[ix].line_number().abs_diff(number)),
                _ => away,
            };
            let unlike = (line.texts.iter().enumerate())
                .filter(|(n, text)| lines.get(ix + n).is_none_or(|line| line.text() != *text))
                .count();
            // Few lines in common, such as blank ones, say nothing.
            let penalty = if unlike * 2 > line.texts.len() {
                1_000
            } else {
                unlike * 20
            };
            away + penalty
        })?;
        Some(self.position(file, line.side, ix))
    }
}
