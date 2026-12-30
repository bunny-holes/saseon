// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/list/cache.rs.
// Changed by saseon: store cumulative section ends instead of a RowEntry for each item.
// Selection and layout share the index. Materialise only the sizes needed by GPUI Base.

//! Where each row of a list in sections stands once the sections are laid end to end: a header, its rows and a footer
//! for each section that has rows, with the size each takes, and the row before or after one.

mod heights;
pub use heights::ItemHeights;

use std::cell::OnceCell;
use std::ops::Range;
use std::rc::Rc;

use gpui::{App, Pixels, Size};

use gpui_base::IndexPath;

/// A row of the list laid end to end: an item, or the header or footer of a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowEntry {
    /// The item at the path.
    Entry(IndexPath),
    /// The header of the section.
    SectionHeader(usize),
    /// The footer of the section.
    SectionFooter(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// The size of an item, of a section's header and of its footer, as one of each was measured: every item is as tall as
/// the others, and so is every header and every footer.
pub struct MeasuredEntrySize {
    /// An item's.
    pub item_size: Size<Pixels>,
    /// A section header's.
    pub section_header_size: Size<Pixels>,
    /// A section footer's.
    pub section_footer_size: Size<Pixels>,
}

impl RowEntry {
    /// The item's path, or the first row of the section a header or footer is of.
    pub fn index(&self) -> IndexPath {
        match self {
            RowEntry::Entry(index_path) => *index_path,
            RowEntry::SectionHeader(ix) => IndexPath::default().section(*ix),
            RowEntry::SectionFooter(ix) => IndexPath::default().section(*ix),
        }
    }

    #[inline]
    /// Whether it is an item.
    pub fn is_entry(&self) -> bool {
        matches!(self, RowEntry::Entry(_))
    }
}

/// Cumulative counts through one section. Empty sections leave both counts unchanged.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct End {
    items: usize,
    entries: usize,
}

/// Item positions shared by the delegate's selection model and the virtual list.
#[doc(hidden)]
#[derive(Clone, Default)]
pub struct SectionIndex(Rc<Vec<End>>);

impl SectionIndex {
    /// Reuse this index when section boundaries are unchanged.
    pub fn updated(&self, count: usize, rows: impl Fn(usize) -> usize) -> Self {
        let mut updated = (self.0.len() != count).then(|| Vec::with_capacity(count));
        let mut end = End::default();
        for section in 0..count {
            let items = rows(section);
            if items != 0 {
                end.items += items;
                end.entries += items + 2;
            }
            // Most frames keep the same counts. Read the delegate once per section,
            // allocating only once the first change is known.
            if updated.is_none() && self.0[section] != end {
                let mut prefix = Vec::with_capacity(count);
                prefix.extend_from_slice(&self.0[..section]);
                updated = Some(prefix);
            }
            if let Some(ends) = &mut updated {
                ends.push(end);
            }
        }
        updated.map_or_else(|| self.clone(), |ends| Self(Rc::new(ends)))
    }

    fn end(&self) -> End {
        self.0.last().copied().unwrap_or_default()
    }

    fn start(&self, section: usize) -> End {
        if section == 0 {
            End::default()
        } else {
            self.0[section - 1]
        }
    }

    /// Number of selectable positions, excluding headers and footers.
    pub fn items_count(&self) -> usize {
        self.end().items
    }

    /// Whether two snapshots have the same section boundaries.
    pub fn same_layout(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// A zero-based item position across sections.
    pub fn row(&self, path: IndexPath) -> Option<usize> {
        let end = self.0.get(path.section)?;
        let start = self.start(path.section).items;
        (path.row < end.items - start).then(|| start + path.row)
    }

    /// Translate a selection position to its section and local row.
    pub fn item(&self, row: usize) -> Option<IndexPath> {
        if row >= self.items_count() {
            return None;
        }
        let section = self.0.partition_point(|end| end.items <= row);
        Some(IndexPath::new(row - self.start(section).items).section(section))
    }

    fn entry(&self, section: usize, at: usize) -> RowEntry {
        let first = self.start(section).entries;
        if at == first {
            RowEntry::SectionHeader(section)
        } else if at + 1 == self.0[section].entries {
            RowEntry::SectionFooter(section)
        } else {
            RowEntry::Entry(IndexPath::new(at - first - 1).section(section))
        }
    }
}

#[derive(Default)]
struct Layout {
    index: SectionIndex,
    measured: MeasuredEntrySize,
    sizes: OnceCell<Rc<Vec<Size<Pixels>>>>,
}

/// An immutable layout shared by a list and its visible-range renderer.
#[derive(Default, Clone)]
pub struct RowsCache(Rc<Layout>);

impl RowsCache {
    /// The section boundaries used by the current frame.
    pub fn index(&self) -> &SectionIndex {
        &self.0.index
    }

    /// The size of every entry for GPUI Base. A height query alone never needs this vector.
    pub fn entries_sizes(&self) -> Rc<Vec<Size<Pixels>>> {
        let layout = &self.0;
        layout
            .sizes
            .get_or_init(|| {
                let mut sizes = Vec::with_capacity(self.len());
                for end in layout.index.0.iter() {
                    if sizes.len() < end.entries {
                        sizes.push(layout.measured.section_header_size);
                        sizes.resize(end.entries - 1, layout.measured.item_size);
                        sizes.push(layout.measured.section_footer_size);
                    }
                }
                Rc::new(sizes)
            })
            .clone()
    }

    /// The combined height of the rows and the two ends of every populated section.
    pub fn height(&self) -> Pixels {
        let measured = self.0.measured;
        let sections = (self.len() - self.items_count()) / 2;
        measured.item_size.height * self.items_count() as f32
            + (measured.section_header_size.height + measured.section_footer_size.height)
                * sections as f32
    }

    /// The item or section boundary at a virtual-list position.
    pub fn get(&self, at: usize) -> Option<RowEntry> {
        self.entries(at..self.len()).next()
    }

    /// Resolve the section once at the start of the viewport, then walk its visible entries.
    pub fn entries(&self, range: Range<usize>) -> impl Iterator<Item = RowEntry> + '_ {
        let index = &self.0.index;
        let mut section = index.0.partition_point(|end| end.entries <= range.start);
        (range.start..range.end.min(self.len())).map(move |at| {
            while index.0[section].entries <= at {
                section += 1;
            }
            index.entry(section, at)
        })
    }

    /// Number of entries including section headers and footers.
    pub fn len(&self) -> usize {
        self.0.index.end().entries
    }

    /// Whether the list has no entries.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Number of items, excluding section boundaries.
    pub fn items_count(&self) -> usize {
        self.0.index.items_count()
    }

    /// The one-based accessibility position, counting items only.
    pub fn item_position_of(&self, path: &IndexPath) -> Option<usize> {
        self.0.index.row(*path).map(|row| row + 1)
    }

    /// The virtual-list position including all preceding section boundaries.
    pub fn position_of(&self, path: &IndexPath) -> Option<usize> {
        self.item_row(*path)?;
        Some(self.0.index.start(path.section).entries + 1 + path.row)
    }

    fn item_row(&self, path: IndexPath) -> Option<usize> {
        if path.column != 0 {
            return None;
        }
        self.0.index.row(path)
    }

    /// The first nonempty section always contributes a header before its first row.
    pub fn first_entry_position(&self) -> Option<usize> {
        (!self.is_empty()).then_some(1)
    }

    /// Previous item with wraparound, skipping empty sections.
    pub fn prev(&self, path: Option<IndexPath>) -> IndexPath {
        let row = path
            .and_then(|path| self.item_row(path))
            .and_then(|row| row.checked_sub(1))
            .unwrap_or_else(|| self.items_count().saturating_sub(1));
        self.0.index.item(row).unwrap_or_default()
    }

    /// Next item with wraparound, skipping empty sections.
    pub fn next(&self, path: Option<IndexPath>) -> IndexPath {
        path.and_then(|path| self.item_row(path))
            .and_then(|row| self.0.index.item(row + 1))
            .or_else(|| self.0.index.item(0))
            .unwrap_or_default()
    }

    /// Reuse the layout index when selection is read or changed between frames.
    #[doc(hidden)]
    pub fn index_for(&self, count: usize, rows: impl Fn(usize) -> usize) -> SectionIndex {
        self.0.index.updated(count, rows)
    }

    /// Refresh section counts and measurements without invalidating prior frame snapshots.
    pub fn prepare_if_needed<F>(
        &mut self,
        sections_count: usize,
        measured_size: MeasuredEntrySize,
        cx: &App,
        rows_count_f: F,
    ) where
        F: Fn(usize, &App) -> usize,
    {
        let index = self.index_for(sections_count, |section| rows_count_f(section, cx));
        self.prepare(index, measured_size);
    }

    fn prepare(&mut self, index: SectionIndex, measured: MeasuredEntrySize) {
        if Rc::ptr_eq(&index.0, &self.0.index.0) && measured == self.0.measured {
            return;
        }
        self.0 = Rc::new(Layout {
            index,
            measured,
            sizes: OnceCell::new(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{px, size};

    fn cache(counts: &[usize]) -> RowsCache {
        let mut rows = RowsCache::default();
        let index = rows.index_for(counts.len(), |s| counts[s]);
        rows.prepare(
            index,
            MeasuredEntrySize {
                item_size: size(px(90.), px(20.)),
                section_header_size: size(px(90.), px(9.)),
                section_footer_size: size(px(90.), px(3.)),
            },
        );
        rows
    }

    #[test]
    fn offsets_ignore_empty_sections_and_keep_the_layout_until_a_change() {
        let mut rows = cache(&[0, 2, 0, 1, 0]);
        assert_eq!(rows.height(), px(84.));
        assert!(rows.0.sizes.get().is_none());
        assert_eq!(rows.len(), 7);
        assert_eq!(rows.items_count(), 3);
        assert_eq!(rows.position_of(&IndexPath::new(0).section(3)), Some(5));
        assert_eq!(rows.position_of(&IndexPath::new(0).section(2)), None);
        assert_eq!(
            rows.position_of(&IndexPath::new(0).section(3).column(1)),
            None
        );
        assert_eq!(
            rows.item_position_of(&IndexPath::new(0).section(3)),
            Some(3)
        );
        assert_eq!(rows.get(7), None);
        assert_eq!(
            rows.entries(2..6).collect::<Vec<_>>(),
            [
                RowEntry::Entry(IndexPath::new(1).section(1)),
                RowEntry::SectionFooter(1),
                RowEntry::SectionHeader(3),
                RowEntry::Entry(IndexPath::new(0).section(3)),
            ]
        );
        let sizes = rows.entries_sizes();
        assert_eq!(
            sizes.iter().map(|size| size.height).collect::<Vec<_>>(),
            [9., 20., 20., 3., 9., 20., 3.].map(px)
        );
        let same = rows.index_for(5, |s| [0, 2, 0, 1, 0][s]);
        rows.prepare(same, rows.0.measured);
        assert!(Rc::ptr_eq(&sizes, &rows.entries_sizes()));
        let prior = rows.clone();
        let moved = rows.index_for(5, |s| [0, 1, 0, 2, 0][s]);
        rows.prepare(moved, rows.0.measured);
        assert_eq!(prior.position_of(&IndexPath::new(1).section(1)), Some(2));
        assert_eq!(rows.position_of(&IndexPath::new(1).section(1)), None);
        assert_eq!(rows.position_of(&IndexPath::new(1).section(3)), Some(5));
        assert!(!Rc::ptr_eq(&sizes, &rows.entries_sizes()));
    }

    #[test]
    fn a_height_or_index_query_needs_only_section_counts() {
        let rows = cache(&[0, 1_000_000, 0, 2]);
        assert_eq!(
            rows.position_of(&IndexPath::new(999_999).section(1)),
            Some(1_000_000)
        );
        assert_eq!(
            rows.item_position_of(&IndexPath::new(1).section(3)),
            Some(1_000_002)
        );
        assert_eq!(rows.get(1_000_002), Some(RowEntry::SectionHeader(3)));
        assert_eq!(rows.height(), px(20_000_064.));
        assert!(rows.0.sizes.get().is_none());
    }

    #[test]
    fn first_entry_position_skips_section_headers() {
        let row_cache = cache(&[2]);

        assert_eq!(row_cache.first_entry_position(), Some(1));
    }

    #[test]
    fn next_from_nothing_skips_empty_leading_sections() {
        // The first section is empty, so IndexPath::default() names no row.
        let row_cache = cache(&[0, 2, 1]);
        assert_eq!(row_cache.next(None), IndexPath::new(0).section(1));

        // With rows in the first section, next from nothing stays on its first row.
        let row_cache = cache(&[2, 1]);
        assert_eq!(row_cache.next(None), IndexPath::default());
    }

    #[test]
    fn test_prev_next() {
        // section 0
        //  row 0
        //  row 1
        // section 1
        //  row 0
        //  row 1
        //  row 2
        //  row 3
        // section 2
        //  row 0
        //  row 1
        //  row 2
        let row_cache = cache(&[2, 4, 3]);

        assert_eq!(
            row_cache.next(Some(IndexPath::new(0).section(0))),
            IndexPath::new(1).section(0)
        );
        assert_eq!(
            row_cache.next(Some(IndexPath::new(1).section(0))),
            IndexPath::new(0).section(1)
        );
        assert_eq!(
            row_cache.next(Some(IndexPath::new(0).section(1))),
            IndexPath::new(1).section(1)
        );
        assert_eq!(
            row_cache.next(Some(IndexPath::new(3).section(1))),
            IndexPath::new(0).section(2)
        );
        assert_eq!(
            row_cache.next(Some(IndexPath::new(0).section(2))),
            IndexPath::new(1).section(2)
        );
        assert_eq!(
            row_cache.next(Some(IndexPath::new(1).section(2))),
            IndexPath::new(2).section(2)
        );
        assert_eq!(
            row_cache.next(Some(IndexPath::new(2).section(2))),
            IndexPath::new(0).section(0)
        );

        assert_eq!(
            row_cache.prev(Some(IndexPath::new(0).section(0))),
            IndexPath::new(2).section(2)
        );
        assert_eq!(
            row_cache.prev(Some(IndexPath::new(1).section(0))),
            IndexPath::new(0).section(0)
        );
        assert_eq!(
            row_cache.prev(Some(IndexPath::new(0).section(1))),
            IndexPath::new(1).section(0)
        );
        assert_eq!(
            row_cache.prev(Some(IndexPath::new(1).section(1))),
            IndexPath::new(0).section(1)
        );
        assert_eq!(
            row_cache.prev(Some(IndexPath::new(3).section(1))),
            IndexPath::new(2).section(1)
        );
        assert_eq!(
            row_cache.prev(Some(IndexPath::new(0).section(2))),
            IndexPath::new(3).section(1)
        );
    }

    #[test]
    fn test_prev_next_with_empty_sections() {
        // section 0: 2 items
        // section 1: 0 items (empty, should be skipped)
        // section 2: 3 items
        // section 3: 0 items (empty, should be skipped)
        // section 4: 1 item
        let row_cache = cache(&[2, 0, 3, 0, 1]);

        // Test next: should skip empty sections
        assert_eq!(
            row_cache.next(Some(IndexPath::new(0).section(0))),
            IndexPath::new(1).section(0)
        );
        assert_eq!(
            row_cache.next(Some(IndexPath::new(1).section(0))),
            IndexPath::new(0).section(2) // Skip section 1 (empty)
        );
        assert_eq!(
            row_cache.next(Some(IndexPath::new(0).section(2))),
            IndexPath::new(1).section(2)
        );
        assert_eq!(
            row_cache.next(Some(IndexPath::new(2).section(2))),
            IndexPath::new(0).section(4) // Skip section 3 (empty)
        );
        assert_eq!(
            row_cache.next(Some(IndexPath::new(0).section(4))),
            IndexPath::new(0).section(0) // Wrap around to first item
        );

        // Test prev: should skip empty sections
        assert_eq!(
            row_cache.prev(Some(IndexPath::new(0).section(0))),
            IndexPath::new(0).section(4) // Wrap around to last item, skip empty sections
        );
        assert_eq!(
            row_cache.prev(Some(IndexPath::new(0).section(2))),
            IndexPath::new(1).section(0) // Skip section 1 (empty)
        );
        assert_eq!(
            row_cache.prev(Some(IndexPath::new(0).section(4))),
            IndexPath::new(2).section(2) // Skip section 3 (empty)
        );
        assert_eq!(
            row_cache.prev(Some(IndexPath::new(1).section(2))),
            IndexPath::new(0).section(2)
        );
        assert_eq!(
            row_cache.prev(Some(IndexPath::new(2).section(2))),
            IndexPath::new(1).section(2)
        );
    }
}
