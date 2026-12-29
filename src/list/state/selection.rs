//! A section header or footer takes space in the virtual list but never takes a selection index.

use std::ops::Range;

use gpui::{App, Context, Entity, Window};
use gpui_base::{SelectionEvents, SelectionKey, SelectionSource};
use saseon_core::selection::Pick;

use super::{IndexPath, ListDelegate, ListEvent, ListState};

/// Built from the current delegate, so programmatic changes also work before the next layout.
/// Each section contributes one range, regardless of how many rows it holds.
struct Items<'a, D> {
    delegate: &'a D,
    sections: Vec<Range<usize>>,
    cx: &'a App,
}

impl<'a, D: ListDelegate> Items<'a, D> {
    fn new(delegate: &'a D, cx: &'a App) -> Self {
        let mut start = 0;
        let sections = (0..delegate.sections_count(cx).max(1))
            .map(|section| {
                let end = start + delegate.items_count(section, cx);
                let range = start..end;
                start = end;
                range
            })
            .collect();
        Self {
            delegate,
            sections,
            cx,
        }
    }

    fn row(&self, item: IndexPath) -> Option<usize> {
        let range = self.sections.get(item.section)?;
        (item.row < range.len()).then(|| range.start + item.row)
    }

    fn item(&self, row: usize) -> Option<IndexPath> {
        let section = self.sections.partition_point(|range| range.end <= row);
        let range = self.sections.get(section)?;
        Some(IndexPath::new(row - range.start).section(section))
    }

    fn enabled(&self, item: IndexPath) -> bool {
        !self.delegate.is_item_disabled(item, self.cx)
    }

    // Search each candidate at most once. Calling the virtual list's position lookup
    // for every disabled item would make a run of disabled items quadratic.
    fn adjacent(&self, from: Option<usize>, down: bool, wrap: bool) -> Option<IndexPath> {
        let count = self.row_count();
        let enabled = |row| self.item(row).filter(|&item| self.enabled(item));
        if down || (!wrap && from.is_none()) {
            let start = from.map_or(0, |row| row + 1);
            (start..count)
                .chain(0..if wrap { start } else { 0 })
                .find_map(enabled)
        } else {
            let end = from.unwrap_or(count);
            (0..end)
                .rev()
                .chain((if wrap { end } else { count }..count).rev())
                .find_map(enabled)
        }
    }
}

impl<D: ListDelegate> SelectionSource for Items<'_, D> {
    fn row_count(&self) -> usize {
        self.sections.last().map_or(0, |range| range.end)
    }

    fn row_key(&self, row: usize) -> Option<SelectionKey> {
        self.delegate.item_key(self.item(row)?, self.cx)
    }
}

impl<D: ListDelegate> ListState<D> {
    /// Allow several selected items. Click to select, Command or Ctrl to toggle, and Shift to
    /// extend across sections. Double-click or Return confirms the lead item.
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.selection.set_multiple(multiple);
        self
    }

    pub(super) fn is_multiple(&self) -> bool {
        self.selection.model().is_multiple()
    }

    /// Subscribe here for [`SelectionChange`](gpui_base::SelectionChange) events in multiple mode.
    pub fn selection_events(&self) -> &Entity<SelectionEvents> {
        self.selection.events()
    }

    /// The selected, enabled items in display order. Keys hidden by a search remain selected
    /// until they reappear. Reading all selected keys can scan the whole list.
    pub fn selected_indices(&self, cx: &App) -> Vec<IndexPath> {
        if !self.is_multiple() {
            return self.selected.into_iter().collect();
        }
        let items = Items::new(&self.delegate, cx);
        self.selection
            .model()
            .selected_rows(&items)
            .into_iter()
            .filter_map(|row| items.item(row))
            .filter(|&item| items.enabled(item))
            .collect()
    }

    /// Replace the selection without scrolling. The first and last enabled items anchor and
    /// lead subsequent Shift ranges. Single-selection lists take only the last item.
    pub fn set_selected_indices(
        &mut self,
        indices: impl IntoIterator<Item = IndexPath>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_multiple() {
            self.set_selected_index(indices.into_iter().last(), window, cx);
            return;
        }
        let items = Items::new(&self.delegate, cx);
        let changed = self.selection.edit(&items, |model, items| {
            let mut rows = indices
                .into_iter()
                .filter_map(|item| {
                    let row = items.row(item)?;
                    items.enabled(item).then_some(row)
                })
                .peekable();
            if rows.peek().is_some() {
                model.select_rows(rows, items)
            } else {
                model.reset(items)
            }
        });
        self.selected = self.selection.lead(&items).and_then(|row| items.item(row));
        self.delegate
            .set_selected_index(self.selected_index(), window, cx);
        self.changed(changed, cx);
    }

    fn changed(&self, changed: bool, cx: &mut Context<Self>) {
        if changed {
            self.selection.emit(cx);
            cx.notify();
        }
    }

    pub(super) fn pick(
        &mut self,
        ix: IndexPath,
        pick: Pick,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let items = Items::new(&self.delegate, cx);
        let Some(row) = items
            .row(ix)
            .filter(|_| self.selectable && items.enabled(ix))
        else {
            return;
        };
        let changed = self.selection.pick(&items, row, pick);
        self.selected = Some(ix);
        self.delegate
            .set_selected_index(self.selected_index(), window, cx);
        cx.emit(ListEvent::Select(ix));
        self.changed(changed, cx);
    }

    /// Keep hidden keys but release the old cursor. A positional selection has no identity
    /// across different search results, even when the two sets have the same length.
    pub(super) fn filter_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items = Items::new(&self.delegate, cx);
        let changed = if self.selection.model().is_keyed() {
            self.selection.invalidate(items.row_count())
        } else {
            self.selection
                .edit(&items, gpui_base::SelectionModel::reset)
        };
        self.selected = None;
        self.delegate.set_selected_index(None, window, cx);
        self.changed(changed, cx);
    }

    /// Move to the next enabled row, wrapping only for an ordinary arrow press.
    pub(crate) fn step(&mut self, down: bool, window: &mut Window, cx: &mut Context<Self>) {
        let items = Items::new(&self.delegate, cx);
        let from = self.selected.and_then(|item| items.row(item));
        if let Some(ix) = items.adjacent(from, down, true) {
            self.select(Some(ix), true, window, cx);
        }
    }

    pub(super) fn extend(&mut self, down: bool, window: &mut Window, cx: &mut Context<Self>) {
        let items = Items::new(&self.delegate, cx);
        let lead = self.selection.lead(&items);
        if let Some(ix) = items.adjacent(lead, down, false) {
            self.pick(ix, Pick::Range { additive: false }, window, cx);
            self.scroll_to_selected_item(window, cx);
        }
    }

    pub(super) fn select_all(&mut self, cx: &mut Context<Self>) {
        let items = Items::new(&self.delegate, cx);
        let changed = self.selection.edit(&items, |model, items| {
            let adds_item = model.selected_count(items) != items.row_count()
                && (0..items.row_count()).any(|row| {
                    items.item(row).is_some_and(|ix| items.enabled(ix))
                        && !model.is_row_selected(row, || items.row_key(row))
                });
            model.select_all(items) && adds_item
        });
        self.changed(changed, cx);
    }
}
