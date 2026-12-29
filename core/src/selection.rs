//! Shared selection behaviour of lists and tables. GPUI Base owns the ranges, keys and endpoints.
//! A control supplies a view of the current rows for each operation and emits one change afterwards.

use gpui::{App, AppContext as _, Entity, Modifiers};
use gpui_base::{SelectionEvents, SelectionModel, SelectionSource};

/// How a pointer press or an arrow key changes the selection.
#[derive(Clone, Copy)]
pub enum Pick {
    /// Replace the selection with the target row.
    Only,
    /// Toggle the target without losing other rows.
    Toggle,
    /// Extend from the anchor, optionally keeping earlier selections.
    Range {
        /// Keep rows selected before the range started.
        additive: bool,
    },
}

impl Pick {
    /// Command on macOS or Control elsewhere makes a press additive.
    pub fn from_modifiers(modifiers: Modifiers, cx: &App) -> Self {
        let additive = modifiers.secondary(cx);
        if modifiers.shift {
            Self::Range { additive }
        } else if additive {
            Self::Toggle
        } else {
            Self::Only
        }
    }
}

/// The multiple-selection model and its stable event source. A single selection retains the
/// control's existing callbacks, without emitting additional events.
pub struct RowSelection {
    model: SelectionModel,
    events: Entity<SelectionEvents>,
    count: usize,
}

impl RowSelection {
    /// New controls default to single selection.
    pub fn new(cx: &mut App) -> Self {
        Self {
            model: SelectionModel::new(),
            events: cx.new(|_| SelectionEvents::new()),
            count: 0,
        }
    }

    /// Set the mode while building the control.
    pub fn set_multiple(&mut self, multiple: bool) {
        self.model.set_multiple(multiple);
    }

    /// Read selection without allocating or rebuilding an index while painting.
    pub fn model(&self) -> &SelectionModel {
        &self.model
    }

    /// Subscribers stay attached across searches and reorders.
    pub fn events(&self) -> &Entity<SelectionEvents> {
        &self.events
    }

    /// Emit after the control has synchronised its lead row with the model.
    pub fn emit(&self, cx: &mut App) {
        self.events.update(cx, SelectionEvents::emit_change);
    }

    /// Invalidate the cached indices after a sort or filter, even when the count is unchanged.
    pub fn invalidate(&mut self, count: usize) -> bool {
        self.count = count;
        self.model.invalidate_rows(count)
    }

    /// Resolve the keyboard endpoint, which may itself have been toggled off.
    pub fn lead(&mut self, rows: &impl SelectionSource) -> Option<usize> {
        self.model.lead_row(rows)
    }

    /// A deselected lead still anchors keyboard navigation, but cannot be confirmed.
    pub fn lead_selected(&self) -> bool {
        self.model
            .lead()
            .is_some_and(|key| self.model.contains(key))
    }

    /// Reconcile the number of rows without scanning the data on every frame.
    pub fn resize(&mut self, count: usize) -> bool {
        count != self.count && self.invalidate(count)
    }

    /// Use identity keys only when the delegate supplies them. Do not infer the key policy
    /// from an empty result set, which may temporarily hide all selected items.
    pub fn edit<S: SelectionSource>(
        &mut self,
        rows: &S,
        edit: impl FnOnce(&mut SelectionModel, &S) -> bool,
    ) -> bool {
        let mut changed = self.resize(rows.row_count());
        if self.count > 0 {
            let keyed = rows.row_key(0).is_some();
            if self.model.is_keyed() != keyed {
                changed |= self.model.set_keyed(keyed, rows);
            }
        }
        changed |= edit(&mut self.model, rows);
        changed
    }

    /// Apply one gesture to a row in display order.
    pub fn pick(&mut self, rows: &impl SelectionSource, row: usize, pick: Pick) -> bool {
        self.edit(rows, |model, rows| match pick {
            Pick::Only => model.select_only(row, rows),
            Pick::Toggle => model.toggle(row, rows),
            Pick::Range { additive } => model.extend_to(row, additive, rows),
        })
    }
}
