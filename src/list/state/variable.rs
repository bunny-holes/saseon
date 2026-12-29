//! Individual item heights for delegates that opt in. Each frame checks the
//! visible rows and spends the remaining budget working ahead off screen.

use std::rc::Rc;

use gpui::{AvailableSpace, Context, Pixels, Size, TextStyle, Window, px, size};
use saseon_kit::list_rows::{ItemHeights, MeasuredEntrySize, RowEntry, RowsCache, SectionIndex};

use super::{ListDelegate, ListState};

/// Number of fresh rows to try in a frame. Visible rows always take priority.
const BATCH: usize = 24;

pub(super) struct Measurements {
    width: Pixels,
    style: TextStyle,
    rem: Pixels,
    scale: f32,
    size: super::Size,
    layout: SectionIndex,
    measured: MeasuredEntrySize,
    heights: ItemHeights,
    /// Item tops exclude section ends from the index, but include their heights.
    tops: Vec<Pixels>,
    pub(super) entries: Rc<Vec<Size<Pixels>>>,
    pub(super) height: Pixels,
}

impl Measurements {
    fn new<D: ListDelegate>(
        list: &ListState<D>,
        sample: MeasuredEntrySize,
        window: &Window,
    ) -> Self {
        Self {
            width: sample.item_size.width,
            style: window.text_style(),
            rem: window.rem_size(),
            scale: window.scale_factor(),
            size: list.options.size,
            layout: list.rows.index().clone(),
            measured: sample,
            heights: ItemHeights::new(list.rows.items_count(), sample.item_size.height),
            tops: Vec::new(),
            entries: Rc::default(),
            height: px(0.),
        }
    }

    fn fits<D: ListDelegate>(
        &self,
        list: &ListState<D>,
        sample: MeasuredEntrySize,
        window: &Window,
    ) -> bool {
        self.width == sample.item_size.width
            && self.measured.section_header_size == sample.section_header_size
            && self.measured.section_footer_size == sample.section_footer_size
            && self.layout.same_layout(list.rows.index())
            && self.size == list.options.size
            && self.rem == window.rem_size()
            && self.scale.to_bits() == window.scale_factor().to_bits()
            && self.style == window.text_style()
    }

    /// Update the GPUI size vector only when an item actually changed. Most
    /// scroll frames can keep both that vector and the index into it.
    fn update_positions(&mut self, rows: &RowsCache) {
        let sizes = Rc::make_mut(&mut self.entries);
        sizes.clear();
        sizes.reserve(rows.len());
        self.tops.clear();
        self.tops.reserve(rows.items_count());
        let heights = self.heights.heights();
        let mut top = px(0.);
        for entry in rows.entries(0..rows.len()) {
            let bounds = match entry {
                RowEntry::SectionHeader(_) => self.measured.section_header_size,
                RowEntry::SectionFooter(_) => self.measured.section_footer_size,
                RowEntry::Entry(_) => {
                    let height = heights[self.tops.len()];
                    self.tops.push(top);
                    size(self.width, height)
                }
            };
            top += bounds.height;
            sizes.push(bounds);
        }
        self.height = top;
    }
}

impl<D: ListDelegate> ListState<D> {
    /// Invalidate measured heights after an edit to offscreen data that keeps
    /// the number of rows the same. Visible rows are checked even without it.
    pub fn invalidate_item_heights(&mut self) {
        if let Some(measurements) = &mut self.measurements {
            measurements.heights.invalidate();
        }
    }

    pub(super) fn measure_variable(
        &mut self,
        sample: MeasuredEntrySize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut measured = self
            .measurements
            .take()
            .filter(|previous| previous.fits(self, sample, window))
            .unwrap_or_else(|| Box::new(Measurements::new(self, sample, window)));
        let fresh = measured.tops.is_empty();
        if fresh {
            measured.update_positions(&self.rows);
        }
        let mut offset = self.scroll.base_handle().offset();
        let first = measured
            .tops
            .partition_point(|top| *top <= -offset.y)
            .saturating_sub(1);
        let anchor = measured.tops[first];
        let target = self
            .deferred_scroll
            .and_then(|(ix, _)| measured.layout.row(ix));
        let extent = self
            .viewport
            .unwrap_or_else(|| window.viewport_size())
            .height;
        let space = size(
            AvailableSpace::Definite(measured.width),
            AvailableSpace::MinContent,
        );
        let before = measured.heights.heights();
        let mut measure = |row: usize| {
            let index = measured
                .layout
                .item(row)
                .expect("item index comes from this layout");
            self.row(index, window, cx)
                .layout_as_root(space, window, cx)
                .height
                .max(px(1.))
        };
        let (at, above, below) = if let Some(target) = target {
            (target, extent, extent)
        } else {
            let y = anchor + offset.y;
            (first, y.max(px(0.)), (extent - y).max(px(0.)))
        };
        let count = measured.heights.remeasure(at, above, below, &mut measure);
        measured
            .heights
            .measure_next(BATCH.saturating_sub(count), &mut measure);
        if !Rc::ptr_eq(&before, &measured.heights.heights()) {
            measured.update_positions(&self.rows);
            if !fresh && offset.y < px(0.) && measured.tops[first] != anchor {
                offset.y -= measured.tops[first] - anchor;
                self.scroll.base_handle().set_offset(offset);
            }
        }
        if !measured.heights.is_complete() {
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        self.measurements = Some(measured);
    }

    pub(super) fn remember_size(
        &mut self,
        size: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if size.width <= px(0.) || size.height <= px(0.) || self.viewport == Some(size) {
            return;
        }
        self.viewport = Some(size);
        cx.on_next_frame(window, |_, _, cx| cx.notify());
    }
}
