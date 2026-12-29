// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.2.0 (418ca938), crates/component/src/list/cache.rs.
// Changed by saseon: separate optional measurements from the section index and document the helpers.

use std::rc::Rc;

use gpui::Pixels;

/// The heights of items sized one by one, across the sections in display order.
///
/// Items near the view are measured before they are drawn and the rest a few
/// per frame, so a long list opens as fast as a short one. An item not measured
/// yet has the height it had before, or that of the first one measured.
pub struct ItemHeights {
    heights: Rc<Vec<Pixels>>,
    measured: Vec<bool>,
    /// Every item before this one is measured.
    next: usize,
}

impl ItemHeights {
    /// Use the first item height until another is measured.
    pub fn new(count: usize, estimate: Pixels) -> Self {
        Self {
            heights: Rc::new(vec![estimate; count]),
            measured: vec![false; count],
            next: 0,
        }
    }

    /// A stable snapshot until a measurement changes.
    pub fn heights(&self) -> Rc<Vec<Pixels>> {
        self.heights.clone()
    }

    fn len(&self) -> usize {
        self.heights.len()
    }

    /// Change the number of items; those added take the last item's height.
    pub fn resize(&mut self, count: usize) {
        if count != self.len() {
            let estimate = self.heights.last().copied().unwrap_or_default();
            Rc::make_mut(&mut self.heights).resize(count, estimate);
            self.measured.resize(count, false);
        }
    }

    /// Measure every item again, keeping the heights as estimates.
    pub fn invalidate(&mut self) {
        self.measured.fill(false);
        self.next = 0;
    }

    /// Whether the background pass has reached the last item.
    pub fn is_complete(&self) -> bool {
        self.next == self.len()
    }

    fn measure(&mut self, row: usize, measure: &mut impl FnMut(usize) -> Pixels) -> bool {
        if self.measured[row] {
            return false;
        }
        let height = measure(row);
        self.measured[row] = true;
        if self.heights[row] != height {
            Rc::make_mut(&mut self.heights)[row] = height;
        }
        true
    }

    /// Measure the items within `extent` before and after the top of `row`,
    /// and return how many were not measured yet.
    pub fn measure_around(
        &mut self,
        row: usize,
        extent: Pixels,
        measure: &mut impl FnMut(usize) -> Pixels,
    ) -> usize {
        let mut count = 0;
        let mut covered = Pixels::ZERO;
        for row in row..self.len() {
            count += self.measure(row, measure) as usize;
            covered += self.heights[row];
            // The list prepares one row past the view.
            if covered - self.heights[row] > extent {
                break;
            }
        }
        covered = Pixels::ZERO;
        for row in (0..row.min(self.len())).rev() {
            if covered > extent {
                break;
            }
            count += self.measure(row, measure) as usize;
            covered += self.heights[row];
        }
        count
    }

    /// Measure the items from `before` above the top of `row` to `after` below
    /// it, again if they were measured, and return how many were not.
    ///
    /// When one has another height than it was measured with, the items beyond
    /// these may have too, so they are to be measured again.
    pub fn remeasure(
        &mut self,
        row: usize,
        before: Pixels,
        after: Pixels,
        measure: &mut impl FnMut(usize) -> Pixels,
    ) -> usize {
        let items_count = self.len();
        let mut count = 0;
        let mut changed = false;
        let mut measure_again = |ix: usize| {
            let height = self.heights[ix];
            let measured = std::mem::take(&mut self.measured[ix]);
            self.measure(ix, measure);
            count += !measured as usize;
            changed |= measured && self.heights[ix] != height;
            self.heights[ix]
        };

        let mut start = row;
        let mut covered = Pixels::ZERO;
        while start > 0 && covered < before {
            start -= 1;
            covered += measure_again(start);
        }
        let mut end = row;
        covered = Pixels::ZERO;
        while end < items_count && covered <= after {
            covered += measure_again(end);
            end += 1;
        }

        if changed {
            self.invalidate();
            self.measured[start..end].fill(true);
        }
        count
    }

    /// Measure up to `count` of the remaining items, from the first one.
    pub fn measure_next(&mut self, mut count: usize, measure: &mut impl FnMut(usize) -> Pixels) {
        while self.next < self.len() {
            if !self.measured[self.next] {
                if count == 0 {
                    return;
                }
                count -= 1;
                self.measure(self.next, measure);
            }
            self.next += 1;
        }
    }
}
