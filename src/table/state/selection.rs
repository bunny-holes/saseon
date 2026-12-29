//! Project a delegate's rows onto GPUI Base's selection model. Sorting only changes the
//! projection. A row key stays attached to its data, including while a filter hides it.

use gpui::{App, Context, Entity, ScrollStrategy};
use gpui_base::{SelectionEvents, SelectionKey, SelectionModel, SelectionSource};
use saseon_core::selection::Pick;

use super::{TableDelegate, TableEvent, TableSelection, TableState};

struct Rows<'a, D> {
    delegate: &'a D,
    count: usize,
    cx: &'a App,
}

impl<'a, D: TableDelegate> Rows<'a, D> {
    fn new(delegate: &'a D, cx: &'a App) -> Self {
        Self {
            delegate,
            count: delegate.rows_count(cx),
            cx,
        }
    }
}

impl<D: TableDelegate> SelectionSource for Rows<'_, D> {
    fn row_count(&self) -> usize {
        self.count
    }

    fn row_key(&self, row: usize) -> Option<SelectionKey> {
        self.delegate.row_key(row, self.cx)
    }
}

impl<D: TableDelegate> TableState<D> {
    /// Enable selection of multiple rows. Command or Ctrl toggles a row, Shift extends
    /// a range, and Command+A or Ctrl+A selects all rows.
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.rows.set_multiple(multiple);
        self
    }

    pub(in crate::table) fn is_multiple(&self) -> bool {
        self.rows.model().is_multiple()
    }

    /// The source of [`SelectionChange`](gpui_base::SelectionChange) events for multiple selection.
    pub fn selection_events(&self) -> &Entity<SelectionEvents> {
        self.rows.events()
    }

    /// Selected rows in the current display order, leaving out rows hidden by a filter.
    pub fn selected_rows(&self, cx: &App) -> Vec<usize> {
        if self.is_multiple() {
            self.rows
                .model()
                .selected_rows(&Rows::new(&self.delegate, cx))
        } else {
            self.selected_row().into_iter().collect()
        }
    }

    /// Count selected rows without building a vector of indices.
    pub fn selected_row_count(&self, cx: &App) -> usize {
        if self.is_multiple() {
            self.rows
                .model()
                .selected_count(&Rows::new(&self.delegate, cx))
        } else {
            usize::from(self.selected_row().is_some())
        }
    }

    /// Check one row while painting. No other row's key is read.
    pub fn is_row_selected(&self, row_ix: usize, cx: &App) -> bool {
        if self.is_multiple() {
            row_ix < self.delegate.rows_count(cx)
                && self
                    .rows
                    .model()
                    .is_row_selected(row_ix, || self.delegate.row_key(row_ix, cx))
        } else {
            self.selected_row() == Some(row_ix)
        }
    }

    /// Replace the selection without scrolling. The first valid row anchors Shift ranges
    /// and the last leads them. Single selection keeps only the last valid row.
    pub fn set_selected_rows(
        &mut self,
        indices: impl IntoIterator<Item = usize>,
        cx: &mut Context<Self>,
    ) {
        let rows = Rows::new(&self.delegate, cx);
        let mut indices = indices.into_iter().filter(|&i| i < rows.count).peekable();
        if indices.peek().is_none() {
            self.clear_selection(cx);
            return;
        }
        if !self.is_multiple() {
            if let Some(index) = indices.last() {
                self.set_selected_row(index, cx);
            }
            return;
        }
        let changed = self
            .rows
            .edit(&rows, |model, rows| model.select_rows(indices, rows));
        let lead = self.rows.lead(&rows);
        self.selection = lead.map_or(TableSelection::None, TableSelection::Row);
        if let Some(index) = lead {
            cx.emit(TableEvent::SelectRow(index));
        }
        if changed {
            self.rows.emit(cx);
        }
        cx.notify();
    }

    pub(super) fn clear_rows(&mut self, cx: &mut Context<Self>) {
        self.selected_key = None;
        if self.is_multiple()
            && self
                .rows
                .edit(&Rows::new(&self.delegate, cx), SelectionModel::reset)
        {
            self.rows.emit(cx);
        }
    }

    pub(super) fn pick_row(
        &mut self,
        index: usize,
        pick: Pick,
        scroll: bool,
        cx: &mut Context<Self>,
    ) {
        let rows = Rows::new(&self.delegate, cx);
        if index >= rows.count {
            return;
        }
        let changed = if self.is_multiple() {
            self.rows.pick(&rows, index, pick)
        } else {
            self.selected_key = rows.row_key(index);
            false
        };
        self.selection = TableSelection::Row(index);
        self.right_clicked_row = None;
        if scroll {
            self.scroll_body_to_row(index, ScrollStrategy::Center, cx);
        }
        cx.emit(TableEvent::SelectRow(index));
        if changed {
            self.rows.emit(cx);
        }
        cx.notify();
    }

    /// `reordered` marks an explicit refresh or a sort, even with the same number of rows.
    pub(super) fn rows_changed(&mut self, reordered: bool, cx: &mut Context<Self>) {
        let rows = Rows::new(&self.delegate, cx);
        if !self.is_multiple() {
            if reordered && let Some(key) = &self.selected_key {
                let matches = |&row: &usize| rows.row_key(row).as_ref() == Some(key);
                let index = self
                    .selected_row()
                    .filter(|&row| row < rows.count)
                    .filter(matches)
                    .or_else(|| (0..rows.count).find(matches));
                self.selection = index.map_or(TableSelection::None, TableSelection::Row);
            }
            return;
        }
        let changed = if reordered {
            self.rows.invalidate(rows.count)
        } else {
            self.rows.resize(rows.count)
        };
        // A toggled-off lead still moves with its key when there are no selected rows.
        if matches!(
            self.selection,
            TableSelection::Row(_) | TableSelection::None
        ) {
            self.selection = self
                .rows
                .lead(&rows)
                .map_or(TableSelection::None, TableSelection::Row);
        }
        if changed {
            self.rows.emit(cx);
        }
    }

    pub(in crate::table) fn extend_rows(&mut self, delta: isize, cx: &mut Context<Self>) {
        if matches!(
            self.selection,
            TableSelection::Cell(..) | TableSelection::Column(_)
        ) {
            cx.propagate();
            return;
        }
        let rows = Rows::new(&self.delegate, cx);
        let Some(last) = rows.count.checked_sub(1) else {
            return;
        };
        let target = self
            .rows
            .lead(&rows)
            .map_or(0, |row| row.saturating_add_signed(delta).min(last));
        self.pick_row(target, Pick::Range { additive: false }, true, cx);
    }

    pub(in crate::table) fn select_all_rows(&mut self, cx: &mut Context<Self>) {
        let rows = Rows::new(&self.delegate, cx);
        let changed = self.rows.edit(&rows, SelectionModel::select_all);
        if self.selected_cell().is_some() || self.selected_col().is_some() {
            self.selection = TableSelection::None;
            cx.notify();
        }
        if changed {
            self.rows.emit(cx);
            cx.notify();
        }
    }
}
