// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/list/cache.rs.
// Changed by saseon: public, for saseon's `list::ListState`, with its fields kept inside and the sizes read by
// `entries_sizes`; `IndexPath` named from `gpui-base`; the helpers no one calls left out; wrote the docs.

//! Where each row of a list in sections stands once the sections are laid end to end: a header, its rows and a footer
//! for each section that has rows, with the size each takes, and the row before or after one.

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
    fn eq_index_path(&self, path: &IndexPath) -> bool {
        match self {
            RowEntry::Entry(index_path) => index_path == path,
            RowEntry::SectionHeader(_) | RowEntry::SectionFooter(_) => false,
        }
    }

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

#[derive(Default, Clone)]
/// The rows of a list in sections laid end to end, kept until the sections' counts or the measured sizes change.
pub struct RowsCache {
    /// Only have section's that have rows.
    entities: Rc<Vec<RowEntry>>,
    items_count: usize,
    /// The sections, the item is number of rows in each section.
    sections: Rc<Vec<usize>>,
    entries_sizes: Rc<Vec<Size<Pixels>>>,
    measured_size: MeasuredEntrySize,
}

impl RowsCache {
    /// The size of each row laid end to end, for the virtual list that draws them.
    pub fn entries_sizes(&self) -> Rc<Vec<Size<Pixels>>> {
        self.entries_sizes.clone()
    }

    /// The row at a place in the rows laid end to end.
    pub fn get(&self, flatten_ix: usize) -> Option<RowEntry> {
        self.entities.get(flatten_ix).cloned()
    }

    /// Returns the number of flattened rows (Includes header, item, footer).
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    /// Whether there are no rows at all.
    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    /// Return the number of items in the cache.
    pub fn items_count(&self) -> usize {
        self.items_count
    }

    /// Returns the 1-based position of the Entry at `path` among all items,
    /// counting across sections and skipping section headers and footers.
    pub fn item_position_of(&self, path: &IndexPath) -> Option<usize> {
        let items_count = *self.sections.get(path.section)?;
        if path.row >= items_count {
            return None;
        }

        Some(self.sections.iter().take(path.section).sum::<usize>() + path.row + 1)
    }

    /// Returns the index of the  Entry with given path in the flattened rows.
    pub fn position_of(&self, path: &IndexPath) -> Option<usize> {
        self.entities
            .iter()
            .position(|p| p.is_entry() && p.eq_index_path(path))
    }

    /// Returns the flattened position of the first item row, skipping section
    /// headers and footers.
    pub fn first_entry_position(&self) -> Option<usize> {
        self.entities.iter().position(RowEntry::is_entry)
    }

    /// Return prev row, if the row is the first in the first section, goes to the last row.
    ///
    /// Empty rows section are skipped.
    pub fn prev(&self, path: Option<IndexPath>) -> IndexPath {
        let path = path.unwrap_or_default();
        let Some(pos) = self.position_of(&path) else {
            return self
                .entities
                .iter()
                .rfind(|entry| entry.is_entry())
                .map(|entry| entry.index())
                .unwrap_or_default();
        };

        if let Some(path) = self
            .entities
            .iter()
            .take(pos)
            .rev()
            .find(|entry| entry.is_entry())
            .map(|entry| entry.index())
        {
            path
        } else {
            self.entities
                .iter()
                .rfind(|entry| entry.is_entry())
                .map(|entry| entry.index())
                .unwrap_or_default()
        }
    }

    /// Returns the next row, if the row is the last in the last section, goes to the first row.
    ///
    /// Empty rows section are skipped.
    pub fn next(&self, path: Option<IndexPath>) -> IndexPath {
        let Some(mut path) = path else {
            return self
                .entities
                .iter()
                .find(|entry| entry.is_entry())
                .map(|entry| entry.index())
                .unwrap_or_default();
        };

        let Some(pos) = self.position_of(&path) else {
            return self
                .entities
                .iter()
                .find(|entry| entry.is_entry())
                .map(|entry| entry.index())
                .unwrap_or_default();
        };

        if let Some(next_path) = self
            .entities
            .iter()
            .skip(pos + 1)
            .find(|entry| entry.is_entry())
            .map(|entry| entry.index())
        {
            path = next_path;
        } else {
            path = self
                .entities
                .iter()
                .find(|entry| entry.is_entry())
                .map(|entry| entry.index())
                .unwrap_or_default()
        }

        path
    }

    /// Lays the sections out again when the count of a section or a measured size has changed since the last time.
    pub fn prepare_if_needed<F>(
        &mut self,
        sections_count: usize,
        measured_size: MeasuredEntrySize,
        cx: &App,
        rows_count_f: F,
    ) where
        F: Fn(usize, &App) -> usize,
    {
        let mut new_sections = vec![];
        for section_ix in 0..sections_count {
            new_sections.push(rows_count_f(section_ix, cx));
        }

        let need_update = new_sections != *self.sections || self.measured_size != measured_size;

        if !need_update {
            return;
        }

        let mut entries_sizes = vec![];
        let mut total_items_count = 0;
        self.measured_size = measured_size;
        self.sections = Rc::new(new_sections);
        self.entities = Rc::new(
            self.sections
                .iter()
                .enumerate()
                .flat_map(|(section, items_count)| {
                    total_items_count += items_count;
                    let mut children = vec![];
                    if *items_count == 0 {
                        return children;
                    }

                    children.push(RowEntry::SectionHeader(section));
                    entries_sizes.push(measured_size.section_header_size);
                    for row in 0..*items_count {
                        children.push(RowEntry::Entry(IndexPath {
                            section,
                            row,
                            ..Default::default()
                        }));
                        entries_sizes.push(measured_size.item_size);
                    }
                    children.push(RowEntry::SectionFooter(section));
                    entries_sizes.push(measured_size.section_footer_size);
                    children
                })
                .collect(),
        );
        self.entries_sizes = Rc::new(entries_sizes);
        self.items_count = total_items_count;
    }
}

#[cfg(test)]
#[expect(
    clippy::field_reassign_with_default,
    reason = "Kit's tests, kept as Kit wrote them"
)]
mod tests {
    use std::rc::Rc;

    use gpui_base::IndexPath;

    use super::{RowEntry, RowsCache};

    fn build_entities(sections: &[usize]) -> Vec<RowEntry> {
        sections
            .iter()
            .enumerate()
            .flat_map(|(section, items_count)| {
                let mut children = vec![];
                if *items_count == 0 {
                    return children;
                }

                children.push(RowEntry::SectionHeader(section));
                for row in 0..*items_count {
                    children.push(RowEntry::Entry(IndexPath {
                        section,
                        row,
                        ..Default::default()
                    }));
                }
                children.push(RowEntry::SectionFooter(section));
                children
            })
            .collect()
    }

    #[test]
    fn first_entry_position_skips_section_headers() {
        let mut row_cache = RowsCache::default();
        row_cache.entities = Rc::new(build_entities(&[2]));

        assert_eq!(row_cache.first_entry_position(), Some(1));
    }

    #[test]
    fn next_from_nothing_skips_empty_leading_sections() {
        let mut row_cache = RowsCache::default();
        // The first section is empty, so IndexPath::default() names no row.
        row_cache.sections = Rc::new(vec![0, 2, 1]);
        row_cache.entities = Rc::new(build_entities(&[0, 2, 1]));
        assert_eq!(row_cache.next(None), IndexPath::new(0).section(1));

        // With rows in the first section, next from nothing stays on its first row.
        row_cache.sections = Rc::new(vec![2, 1]);
        row_cache.entities = Rc::new(build_entities(&[2, 1]));
        assert_eq!(row_cache.next(None), IndexPath::default());
    }

    #[test]
    fn test_prev_next() {
        let mut row_cache = RowsCache::default();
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
        row_cache.sections = Rc::new(vec![2, 4, 3]);
        row_cache.entities = Rc::new(build_entities(&[2, 4, 3]));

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
        let mut row_cache = RowsCache::default();
        // section 0: 2 items
        // section 1: 0 items (empty, should be skipped)
        // section 2: 3 items
        // section 3: 0 items (empty, should be skipped)
        // section 4: 1 item
        row_cache.sections = Rc::new(vec![2, 0, 3, 0, 1]);
        row_cache.entities = Rc::new(build_entities(&[2, 0, 3, 0, 1]));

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
