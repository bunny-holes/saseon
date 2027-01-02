//! [`TableState`]: a [`DataTable`](super::DataTable)'s rows, columns and selection, as GPUI Kit's, drawn in the line
//! language.

mod selection;

use std::ops::Range;

use gpui::{
    AnyElement, App, AppContext as _, ClickEvent, Context, DragMoveEvent, EntityId, EventEmitter,
    FocusHandle, Focusable, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement as _, Pixels, Render, Role, ScrollEvent, ScrollStrategy, SharedString,
    StatefulInteractiveElement as _, Styled as _, TextAlign, UniformListScrollHandle, Window, div,
    prelude::FluentBuilder as _, px, svg, uniform_list,
};
use gpui_base::actions::{
    Cancel, SelectDown, SelectFirst, SelectLast, SelectNextColumn, SelectPageDown, SelectPageUp,
    SelectPrevColumn, SelectUp,
};
use gpui_base::{Scrollbar, SelectionKey, VirtualListScrollHandle};
use saseon_core::selection::{Pick, RowSelection};

use super::data_table::TableOptions;
use super::{Column, ColumnFixed, ColumnSort, TableDelegate};
use crate::draw::{Radius, Stroke, chosen_plate, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::menu::ContextMenuExt as _;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Tone, making, turned};

/// The width of the row header, the narrow column before the cells that picks a whole row in cell selection.
const ROW_HEADER_WIDTH: Pixels = px(24.);

/// The width of the handle on a column's edge that resizes it.
const RESIZE_HANDLE_WIDTH: Pixels = px(6.);

/// The current selection of a table, as one value.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum TableSelection {
    /// Nothing is selected.
    #[default]
    None,
    /// A row is selected.
    Row(usize),
    /// A column is selected.
    Column(usize),
    /// A cell is selected, as `(row_ix, col_ix)`.
    Cell(usize, usize),
}

/// What a table tells those who subscribe to its [`TableState`].
#[derive(Clone, Debug, PartialEq)]
pub enum TableEvent {
    /// A row was selected, by a press or a key.
    SelectRow(usize),
    /// A row was pressed twice.
    DoubleClickedRow(usize),
    /// A column was selected.
    SelectColumn(usize),
    /// A cell was selected, as `(row_ix, col_ix)`, by a press or a key.
    SelectCell(usize, usize),
    /// A cell was pressed twice, as `(row_ix, col_ix)`.
    DoubleClickedCell(usize, usize),
    /// The columns' widths changed: every column's, in order.
    ColumnWidthsChanged(Vec<Pixels>),
    /// The column at the first index was moved to the second.
    MoveColumn(usize, usize),
    /// The right button was pressed on a row, or on no row.
    RightClickedRow(Option<usize>),
    /// The right button was pressed on a cell, as `(row_ix, col_ix)`, in cell selection.
    RightClickedCell(usize, usize),
    /// The selection was cleared.
    ClearSelection,
}

/// The rows and columns in view.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableVisibleRange {
    rows: Range<usize>,
    cols: Range<usize>,
}

impl TableVisibleRange {
    /// The rows in view that scroll, by their index in the table; the frozen rows stand before them.
    #[must_use]
    pub fn rows(&self) -> &Range<usize> {
        &self.rows
    }

    /// The columns in view.
    #[must_use]
    pub fn cols(&self) -> &Range<usize> {
        &self.cols
    }
}

/// What the pointer drags when it moves a column: drawn under the pointer as the column's name.
#[derive(Clone)]
struct DragColumn {
    entity_id: EntityId,
    name: SharedString,
    width: Pixels,
    col_ix: usize,
}

impl Render for DragColumn {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .px(unit(12.))
            .py(unit(4.))
            .w(self.width.max(px(80.)))
            .fill(Fill::Panel2, theme)
            .tone(Tone::Muted, theme)
            .rule(Side::Around, Tone::Hair, theme)
            .rounded(crate::draw::Radius::Key)
            .step(Step::Label)
            .child(self.name.clone())
    }
}

/// What the pointer drags when it resizes a column: nothing drawn.
#[derive(Clone)]
struct ResizeColumn(EntityId);

impl Render for ResizeColumn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

/// A column being resized: which, and where the pointer and its edge were when it started.
#[derive(Clone, Copy)]
struct Resizing {
    col_ix: usize,
    from_x: Pixels,
    from_width: Pixels,
}

/// A data table's state, which the app's [`TableDelegate`] fills: its columns as they stand (their widths, their order,
/// their sort), the selection of a row, a column or a cell, and the scroll, as GPUI Kit's `TableState`. Its switches
/// are public fields, as Kit's are, and builders.
#[expect(
    clippy::struct_excessive_bools,
    reason = "GPUI Kit's switches are public bool fields"
)]
pub struct TableState<D: TableDelegate> {
    focus_handle: FocusHandle,
    delegate: D,
    pub(super) options: TableOptions,
    columns: Vec<Column>,
    /// Whether the selection goes round from the last to the first, and back; true by default.
    pub loop_selection: bool,
    /// Whether a column can be selected, by its header; true by default.
    pub col_selectable: bool,
    /// Whether a row can be selected; true by default.
    pub row_selectable: bool,
    select_on_modifier_click: bool,
    /// Whether a cell can be selected, in place of a row; false by default. A row header stands before the cells to
    /// select the whole row, unless [`Self::row_header`] is off.
    pub cell_selectable: bool,
    /// Whether the row header stands before the cells in cell selection; true by default. Without it, pressing the
    /// selected cell again selects its row.
    pub row_header: bool,
    /// Whether the sortable columns can be sorted by their header; true by default.
    pub sortable: bool,
    sort_columns: Option<Vec<(SharedString, ColumnSort)>>,
    /// Whether a column can be resized by its edge; true by default.
    pub col_resizable: bool,
    /// Whether a column can be dragged to another place; true by default.
    pub col_movable: bool,
    /// Whether the fixed columns stay at their side as the table scrolls across; true by default.
    pub col_fixed: bool,
    frozen_rows: usize,
    /// The scroll of the rows under the frozen ones, by their index among those rows.
    pub vertical_scroll_handle: UniformListScrollHandle,
    /// The scroll across the columns that are not fixed.
    pub horizontal_scroll_handle: VirtualListScrollHandle,
    selection: TableSelection,
    rows: RowSelection,
    selected_key: Option<SelectionKey>,
    right_clicked_row: Option<usize>,
    right_clicked_cell: Option<(usize, usize)>,
    visible_range: TableVisibleRange,
    resizing: Option<Resizing>,
    loading_more: bool,
    pub(super) focus_ring: bool,
}

impl<D: TableDelegate> TableState<D> {
    /// A table of what `delegate` holds.
    pub fn new(delegate: D, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            delegate,
            options: TableOptions::default(),
            columns: Vec::new(),
            loop_selection: true,
            col_selectable: true,
            row_selectable: true,
            select_on_modifier_click: true,
            cell_selectable: false,
            row_header: true,
            sortable: true,
            sort_columns: None,
            col_resizable: true,
            col_movable: true,
            col_fixed: true,
            frozen_rows: 0,
            vertical_scroll_handle: UniformListScrollHandle::new(),
            horizontal_scroll_handle: VirtualListScrollHandle::new(),
            selection: TableSelection::None,
            rows: RowSelection::new(cx),
            selected_key: None,
            right_clicked_row: None,
            right_clicked_cell: None,
            visible_range: TableVisibleRange::default(),
            resizing: None,
            loading_more: false,
            focus_ring: true,
        };
        this.prepare_columns(cx);
        this
    }

    /// The delegate.
    pub fn delegate(&self) -> &D {
        &self.delegate
    }

    /// The delegate, to change; [`Self::refresh`] after changing its columns.
    pub fn delegate_mut(&mut self) -> &mut D {
        &mut self.delegate
    }

    /// Whether the selection goes round; see [`Self::loop_selection`](field@Self::loop_selection).
    #[must_use]
    pub fn loop_selection(mut self, loop_selection: bool) -> Self {
        self.loop_selection = loop_selection;
        self
    }

    /// Whether a column can be dragged to another place.
    #[must_use]
    pub fn col_movable(mut self, col_movable: bool) -> Self {
        self.col_movable = col_movable;
        self
    }

    /// Whether a column can be resized by its edge.
    #[must_use]
    pub fn col_resizable(mut self, col_resizable: bool) -> Self {
        self.col_resizable = col_resizable;
        self
    }

    /// Whether the sortable columns can be sorted.
    #[must_use]
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Sort by more than one column: a press with Shift adds a column to the sort, and the delegate is asked
    /// [`TableDelegate::perform_multi_sort`] in place of [`TableDelegate::perform_sort`].
    #[must_use]
    pub fn multi_sort(mut self, enabled: bool) -> Self {
        self.sort_columns = enabled.then(|| {
            self.columns
                .iter()
                .filter_map(|column| {
                    let sort = column.sort?;
                    (sort != ColumnSort::Default).then(|| (column.key.clone(), sort))
                })
                .collect()
        });
        self
    }

    /// Whether a row can be selected.
    #[must_use]
    pub fn row_selectable(mut self, row_selectable: bool) -> Self {
        self.row_selectable = row_selectable;
        self
    }

    /// Whether a press with the secondary modifier (⌘ on macOS, Ctrl elsewhere) or Shift selects the row; true by
    /// default. Turn it off when the delegate keeps a selection of many rows of its own.
    #[must_use]
    pub fn select_on_modifier_click(mut self, select_on_modifier_click: bool) -> Self {
        self.select_on_modifier_click = select_on_modifier_click;
        self
    }

    /// Whether a column can be selected.
    #[must_use]
    pub fn col_selectable(mut self, col_selectable: bool) -> Self {
        self.col_selectable = col_selectable;
        self
    }

    /// Whether a cell can be selected, in place of a row.
    #[must_use]
    pub fn cell_selectable(mut self, cell_selectable: bool) -> Self {
        self.cell_selectable = cell_selectable;
        self
    }

    /// Whether the row header stands before the cells in cell selection.
    #[must_use]
    pub fn row_header(mut self, row_header: bool) -> Self {
        self.row_header = row_header;
        self
    }

    /// Keep the first `count` rows under the header as the others scroll.
    #[must_use]
    pub fn frozen_rows(mut self, count: usize) -> Self {
        self.frozen_rows = count;
        self
    }

    /// Keep the first `count` rows under the header as the others scroll.
    pub fn set_frozen_rows(&mut self, count: usize, cx: &mut Context<Self>) {
        if self.frozen_rows != count {
            self.frozen_rows = count;
            cx.notify();
        }
    }

    /// How many rows stand frozen: as many as asked, of the rows there are.
    pub fn frozen_row_count(&self, cx: &App) -> usize {
        self.frozen_rows.min(self.delegate.rows_count(cx))
    }

    /// Reread the columns and resolve selected row keys after replacing or reordering the data.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.prepare_columns(cx);
        self.rows_changed(true, cx);
        cx.notify();
    }

    /// Read the groups over the header again; they are read as the table is drawn, so this only draws it again.
    pub fn refresh_header_layout(&mut self, cx: &mut Context<Self>) {
        cx.notify();
    }

    /// Scroll the row at `row_ix` to the top of the rows that scroll.
    pub fn scroll_to_row(&mut self, row_ix: usize, cx: &mut Context<Self>) {
        self.scroll_body_to_row(row_ix, ScrollStrategy::Top, cx);
        cx.notify();
    }

    /// Scroll across until the column at `col_ix` is in view; a fixed column always is.
    pub fn scroll_to_col(&mut self, col_ix: usize, cx: &mut Context<Self>) {
        let Some(column) = self.columns.get(col_ix) else {
            return;
        };
        if self.is_fixed(column).is_some() {
            return;
        }
        let left: Pixels = self
            .scrolling_cols()
            .take_while(|&ix| ix < col_ix)
            .map(|ix| self.columns[ix].width)
            .sum();
        let right = left + column.width;
        let viewport = self.horizontal_scroll_handle.bounds().size.width;
        let mut offset = self.horizontal_scroll_handle.offset();
        if left + offset.x < px(0.) || viewport <= px(0.) {
            offset.x = -left;
        } else if right + offset.x > viewport {
            offset.x = viewport - right;
        }
        self.horizontal_scroll_handle.set_offset(offset);
        cx.notify();
    }

    /// The selection, as one value.
    pub fn selection(&self) -> TableSelection {
        match self.selection {
            TableSelection::Row(_) if self.is_multiple() && !self.rows.lead_selected() => {
                TableSelection::None
            }
            selection => selection,
        }
    }

    /// The selected row, if a row is selected.
    pub fn selected_row(&self) -> Option<usize> {
        match self.selection() {
            TableSelection::Row(row_ix) => Some(row_ix),
            _ => None,
        }
    }

    /// Select the row at `row_ix`.
    pub fn set_selected_row(&mut self, row_ix: usize, cx: &mut Context<Self>) {
        self.select_row(row_ix, false, cx);
    }

    /// The row the right button was last pressed on.
    pub fn right_clicked_row(&self) -> Option<usize> {
        self.right_clicked_row
    }

    /// The cell the right button was last pressed on, in cell selection.
    pub fn right_clicked_cell(&self) -> Option<(usize, usize)> {
        self.right_clicked_cell
    }

    /// Mark `row` as the one the right button was pressed on, or none.
    pub fn set_right_clicked_row(&mut self, row: Option<usize>, cx: &mut Context<Self>) {
        self.right_clicked_row = row;
        cx.notify();
    }

    /// The selected column, if a column is selected.
    pub fn selected_col(&self) -> Option<usize> {
        match self.selection {
            TableSelection::Column(col_ix) => Some(col_ix),
            _ => None,
        }
    }

    /// Select the column at `col_ix`.
    pub fn set_selected_col(&mut self, col_ix: usize, cx: &mut Context<Self>) {
        self.select_col(col_ix, cx);
    }

    /// The selected cell, as `(row_ix, col_ix)`, if a cell is selected.
    pub fn selected_cell(&self) -> Option<(usize, usize)> {
        match self.selection {
            TableSelection::Cell(row_ix, col_ix) => Some((row_ix, col_ix)),
            _ => None,
        }
    }

    /// Select the cell at `row_ix` and `col_ix`.
    pub fn set_selected_cell(&mut self, row_ix: usize, col_ix: usize, cx: &mut Context<Self>) {
        self.select_cell(row_ix, col_ix, false, cx);
    }

    /// Select what `selection` says, telling it as a press would.
    pub fn set_selection(&mut self, selection: TableSelection, cx: &mut Context<Self>) {
        match selection {
            TableSelection::None => self.clear_selection(cx),
            TableSelection::Row(row_ix) => self.select_row(row_ix, false, cx),
            TableSelection::Column(col_ix) => self.select_col(col_ix, cx),
            TableSelection::Cell(row_ix, col_ix) => self.select_cell(row_ix, col_ix, false, cx),
        }
    }

    /// Select nothing.
    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.selection = TableSelection::None;
        self.clear_rows(cx);
        self.right_clicked_row = None;
        self.right_clicked_cell = None;
        cx.emit(TableEvent::ClearSelection);
        cx.notify();
    }

    /// The rows and columns in view.
    pub fn visible_range(&self) -> &TableVisibleRange {
        &self.visible_range
    }

    /// The names of the columns, in order.
    pub fn headers(&self, _: &App) -> Vec<String> {
        self.columns
            .iter()
            .map(|column| column.name.to_string())
            .collect()
    }

    /// Every row's words, by [`TableDelegate::cell_text`], under the columns' names: the table to write out.
    pub fn dump(&self, cx: &App) -> (Vec<String>, Vec<Vec<String>>) {
        self.dump_range(0..self.delegate.rows_count(cx), cx)
    }

    /// The words of the rows in `range`, under the columns' names.
    pub fn dump_range(&self, range: Range<usize>, cx: &App) -> (Vec<String>, Vec<Vec<String>>) {
        let rows_count = self.delegate.rows_count(cx);
        let range = range.start.min(rows_count)..range.end.min(rows_count);
        let rows = range
            .map(|row_ix| {
                (0..self.columns.len())
                    .map(|col_ix| self.delegate.cell_text(row_ix, col_ix, cx))
                    .collect()
            })
            .collect();
        (self.headers(cx), rows)
    }

    /// The width of the column at `col_ix` as it stands.
    pub fn col_width(&self, col_ix: usize) -> Option<Pixels> {
        self.columns.get(col_ix).map(|column| column.width)
    }

    /// Fit the column at `col_ix` to the width [`TableDelegate::fit_column`] gives, with the cell's room, between the
    /// column's least and greatest width; whether it changed.
    pub fn fit_col(&mut self, col_ix: usize, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(content) = self.delegate.fit_column(col_ix, window, cx) else {
            return false;
        };
        let room = self.paddings(col_ix);
        let Some(column) = self.columns.get_mut(col_ix) else {
            return false;
        };
        let width = (content + room.left + room.right).clamp(column.min_width, column.max_width);
        if width == column.width {
            return false;
        }
        column.width = width;
        self.widths_changed(cx);
        true
    }

    fn prepare_columns(&mut self, cx: &App) {
        let count = self.delegate.columns_count(cx);
        self.columns = (0..count).map(|ix| self.delegate.column(ix, cx)).collect();
        if let Some(sorted) = &mut self.sort_columns {
            let keys: Vec<_> = self
                .columns
                .iter()
                .map(|column| column.key.clone())
                .collect();
            sorted.retain(|(key, _)| keys.contains(key));
        }
    }

    fn widths_changed(&mut self, cx: &mut Context<Self>) {
        let widths = self.columns.iter().map(|column| column.width).collect();
        cx.emit(TableEvent::ColumnWidthsChanged(widths));
        cx.notify();
    }

    fn paddings(&self, col_ix: usize) -> gpui::Edges<Pixels> {
        self.columns
            .get(col_ix)
            .and_then(|column| column.paddings)
            .unwrap_or_else(|| self.options.size.table_cell_padding())
    }

    /// The side `column` stays at, when fixed columns are on.
    fn is_fixed(&self, column: &Column) -> Option<ColumnFixed> {
        column.fixed.filter(|_| self.col_fixed)
    }

    fn cols_fixed(&self, side: ColumnFixed) -> impl Iterator<Item = usize> + '_ {
        (0..self.columns.len()).filter(move |&ix| self.is_fixed(&self.columns[ix]) == Some(side))
    }

    fn scrolling_cols(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.columns.len()).filter(move |&ix| self.is_fixed(&self.columns[ix]).is_none())
    }

    fn has_row_header(&self) -> bool {
        self.cell_selectable && self.row_header
    }

    fn row_height(&self) -> Pixels {
        self.options.size.table_row_height()
    }

    fn scroll_body_to_row(&self, row_ix: usize, strategy: ScrollStrategy, cx: &App) {
        if let Some(ix) = row_ix.checked_sub(self.frozen_row_count(cx)) {
            self.vertical_scroll_handle.scroll_to_item(ix, strategy);
        }
    }

    fn select_row(&mut self, row_ix: usize, scroll: bool, cx: &mut Context<Self>) {
        self.pick_row(row_ix, Pick::Only, scroll, cx);
    }

    fn select_col(&mut self, col_ix: usize, cx: &mut Context<Self>) {
        if !self
            .columns
            .get(col_ix)
            .is_some_and(|column| column.selectable)
        {
            return;
        }
        self.selection = TableSelection::Column(col_ix);
        self.clear_rows(cx);
        cx.emit(TableEvent::SelectColumn(col_ix));
        cx.notify();
    }

    fn select_cell(&mut self, row_ix: usize, col_ix: usize, scroll: bool, cx: &mut Context<Self>) {
        if row_ix >= self.delegate.rows_count(cx)
            || !self
                .columns
                .get(col_ix)
                .is_some_and(|column| column.selectable)
        {
            return;
        }
        self.selection = TableSelection::Cell(row_ix, col_ix);
        self.clear_rows(cx);
        self.right_clicked_cell = None;
        if scroll {
            self.scroll_body_to_row(row_ix, ScrollStrategy::Center, cx);
            self.scroll_to_col(col_ix, cx);
        }
        cx.emit(TableEvent::SelectCell(row_ix, col_ix));
        cx.notify();
    }

    /// The selectable column `step` columns from `from`, going round when the selection loops.
    fn next_col(&self, from: usize, forward: bool) -> Option<usize> {
        let count = self.columns.len();
        let mut at = from;
        for _ in 0..count {
            at = match (forward, at) {
                (true, at) if at + 1 < count => at + 1,
                (true, _) if self.loop_selection => 0,
                (false, 0) if self.loop_selection => count.checked_sub(1)?,
                (false, at) if at > 0 => at - 1,
                _ => return None,
            };
            if self.columns[at].selectable {
                return Some(at);
            }
        }
        None
    }

    fn next_row(&self, from: Option<usize>, by: isize, cx: &App) -> Option<usize> {
        let count = self.delegate.rows_count(cx);
        let last = count.checked_sub(1)?;
        let Some(from) = from else {
            return Some(if by < 0 { last } else { 0 });
        };
        let to = from.checked_add_signed(by);
        Some(match to {
            Some(to) if to <= last => to,
            _ if by.unsigned_abs() > 1 => {
                if by < 0 {
                    0
                } else {
                    last
                }
            }
            _ if self.loop_selection => {
                if by < 0 {
                    last
                } else {
                    0
                }
            }
            _ => from,
        })
    }

    fn move_rows(&mut self, by: isize, cx: &mut Context<Self>) {
        match self.selection {
            TableSelection::Cell(row_ix, col_ix) => {
                if let Some(row_ix) = self.next_row(Some(row_ix), by, cx) {
                    self.select_cell(row_ix, col_ix, true, cx);
                }
            }
            TableSelection::Column(_) => {}
            TableSelection::Row(row_ix) => {
                if let Some(row_ix) = self.next_row(Some(row_ix), by, cx) {
                    self.select_row(row_ix, true, cx);
                }
            }
            TableSelection::None => {
                if self.cell_selectable {
                    let first = (0..self.columns.len()).find(|&ix| self.columns[ix].selectable);
                    if let (Some(row_ix), Some(col_ix)) = (self.next_row(None, by, cx), first) {
                        self.select_cell(row_ix, col_ix, true, cx);
                    }
                } else if self.row_selectable
                    && let Some(row_ix) = self.next_row(None, by, cx)
                {
                    self.select_row(row_ix, true, cx);
                }
            }
        }
    }

    fn move_cols(&mut self, forward: bool, cx: &mut Context<Self>) {
        match self.selection {
            TableSelection::Cell(row_ix, col_ix) => {
                if let Some(col_ix) = self.next_col(col_ix, forward) {
                    self.select_cell(row_ix, col_ix, true, cx);
                }
            }
            TableSelection::Column(col_ix) => {
                if let Some(col_ix) = self.next_col(col_ix, forward) {
                    self.select_col(col_ix, cx);
                    self.scroll_to_col(col_ix, cx);
                }
            }
            TableSelection::Row(_) | TableSelection::None => {}
        }
    }

    pub(super) fn page(&self) -> isize {
        let rows = self.visible_range.rows.len().max(1);
        isize::try_from(rows).unwrap_or(isize::MAX)
    }

    pub(super) fn action_cancel(&mut self, _: &Cancel, _: &mut Window, cx: &mut Context<Self>) {
        if self.selection == TableSelection::None && self.selected_row_count(cx) == 0 {
            cx.propagate();
            return;
        }
        self.clear_selection(cx);
    }

    pub(super) fn action_select_prev(
        &mut self,
        _: &SelectUp,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_rows(-1, cx);
    }

    pub(super) fn action_select_next(
        &mut self,
        _: &SelectDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_rows(1, cx);
    }

    pub(super) fn action_select_prev_col(
        &mut self,
        _: &SelectPrevColumn,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_cols(false, cx);
    }

    pub(super) fn action_select_next_col(
        &mut self,
        _: &SelectNextColumn,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_cols(true, cx);
    }

    pub(super) fn action_select_first(
        &mut self,
        _: &SelectFirst,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_end(false, cx);
    }

    pub(super) fn action_select_last(
        &mut self,
        _: &SelectLast,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_end(true, cx);
    }

    /// Home and End: the first or last cell of the row, the first or last column, or the first or last row.
    fn select_end(&mut self, last: bool, cx: &mut Context<Self>) {
        let ends = |this: &Self| {
            let mut cols = (0..this.columns.len()).filter(|&ix| this.columns[ix].selectable);
            if last { cols.next_back() } else { cols.next() }
        };
        match self.selection {
            TableSelection::Cell(row_ix, _) => {
                if let Some(col_ix) = ends(self) {
                    self.select_cell(row_ix, col_ix, true, cx);
                }
            }
            TableSelection::Column(_) => {
                if let Some(col_ix) = ends(self) {
                    self.select_col(col_ix, cx);
                    self.scroll_to_col(col_ix, cx);
                }
            }
            TableSelection::Row(_) | TableSelection::None => {
                let count = self.delegate.rows_count(cx);
                if self.row_selectable && count > 0 {
                    self.select_row(if last { count - 1 } else { 0 }, true, cx);
                }
            }
        }
    }

    pub(super) fn action_select_page_up(
        &mut self,
        _: &SelectPageUp,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_rows(-self.page(), cx);
    }

    pub(super) fn action_select_page_down(
        &mut self,
        _: &SelectPageDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_rows(self.page(), cx);
    }

    pub(super) fn perform_sort(
        &mut self,
        col_ix: usize,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.sortable {
            return;
        }
        let Some((key, sort)) = self
            .columns
            .get(col_ix)
            .and_then(|column| Some((column.key.clone(), column.sort?)))
        else {
            return;
        };
        let next = |sort| match sort {
            ColumnSort::Ascending => ColumnSort::Default,
            ColumnSort::Descending => ColumnSort::Ascending,
            ColumnSort::Default => ColumnSort::Descending,
        };
        if let Some(mut sorted) = self.sort_columns.take() {
            let at = sorted.iter().position(|(k, _)| *k == key);
            let sort = next(at.map_or(ColumnSort::Default, |at| sorted[at].1));
            if !extend {
                sorted.clear();
            }
            match (at.filter(|_| extend), sort) {
                (Some(at), ColumnSort::Default) => {
                    sorted.remove(at);
                }
                (Some(at), sort) => sorted[at].1 = sort,
                (None, ColumnSort::Default) => {}
                (None, sort) => sorted.push((key, sort)),
            }
            self.delegate.perform_multi_sort(&sorted, window, cx);
            self.rows_changed(true, cx);
            self.sort_columns = Some(sorted);
            cx.notify();
            return;
        }
        let sort = next(sort);
        for (ix, column) in self.columns.iter_mut().enumerate() {
            if ix == col_ix {
                column.sort = Some(sort);
            } else if column.sort.is_some() {
                column.sort = Some(ColumnSort::Default);
            }
        }
        self.delegate.perform_sort(col_ix, sort, window, cx);
        self.rows_changed(true, cx);
        cx.notify();
    }

    /// How the column at `col_ix` is sorted now.
    fn sort_of(&self, col_ix: usize) -> Option<ColumnSort> {
        let column = self.columns.get(col_ix)?;
        let sort = column.sort?;
        Some(match &self.sort_columns {
            Some(sorted) => sorted
                .iter()
                .find(|(key, _)| *key == column.key)
                .map_or(ColumnSort::Default, |(_, sort)| *sort),
            None => sort,
        })
    }

    fn move_column(
        &mut self,
        col_ix: usize,
        to_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if col_ix == to_ix || col_ix >= self.columns.len() || to_ix >= self.columns.len() {
            return;
        }
        self.delegate.move_column(col_ix, to_ix, window, cx);
        let column = self.columns.remove(col_ix);
        self.columns.insert(to_ix, column);
        cx.emit(TableEvent::MoveColumn(col_ix, to_ix));
        cx.notify();
    }

    fn on_row_click(&mut self, row_ix: usize, event: &ClickEvent, cx: &mut Context<Self>) {
        if event.click_count() > 1 {
            cx.emit(TableEvent::DoubleClickedRow(row_ix));
            return;
        }
        let modifiers = event.modifiers();
        if self.is_multiple() && self.row_selectable {
            self.pick_row(row_ix, Pick::from_modifiers(modifiers, cx), false, cx);
            return;
        }
        if !self.select_on_modifier_click && (modifiers.secondary(cx) || modifiers.shift) {
            return;
        }
        if self.row_selectable {
            self.select_row(row_ix, false, cx);
        }
    }

    fn on_cell_click(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        event: &ClickEvent,
        cx: &mut Context<Self>,
    ) {
        if event.click_count() > 1 {
            cx.emit(TableEvent::DoubleClickedCell(row_ix, col_ix));
            return;
        }
        let again = self.selection == TableSelection::Cell(row_ix, col_ix);
        let modifiers = event.modifiers();
        let modified = modifiers.secondary(cx) || modifiers.shift;
        if again
            && !self.row_header
            && self.row_selectable
            && (!modified || self.select_on_modifier_click)
        {
            self.select_row(row_ix, false, cx);
        } else {
            self.select_cell(row_ix, col_ix, false, cx);
        }
    }

    fn on_right_click(&mut self, row_ix: usize, col_ix: Option<usize>, cx: &mut Context<Self>) {
        self.right_clicked_row = Some(row_ix);
        cx.emit(TableEvent::RightClickedRow(Some(row_ix)));
        if self.cell_selectable
            && let Some(col_ix) = col_ix
        {
            self.right_clicked_cell = Some((row_ix, col_ix));
            cx.emit(TableEvent::RightClickedCell(row_ix, col_ix));
        }
        cx.notify();
    }

    fn on_wheel(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let delta = event.delta.pixel_delta(window.line_height());
        let across = if event.modifiers.shift && delta.x == px(0.) {
            delta.y
        } else {
            delta.x
        };
        if across == px(0.) {
            return;
        }
        let max = self.horizontal_scroll_handle.max_offset().x;
        let mut offset = self.horizontal_scroll_handle.offset();
        let x = (offset.x + across).clamp(-max, px(0.));
        if x != offset.x {
            offset.x = x;
            self.horizontal_scroll_handle.set_offset(offset);
            cx.notify();
        }
    }

    fn on_resize_move(&mut self, event: &DragMoveEvent<ResizeColumn>, cx: &mut Context<Self>) {
        if event.drag(cx).0 != cx.entity_id() {
            return;
        }
        let Some(resizing) = self.resizing else {
            return;
        };
        let Some(column) = self.columns.get_mut(resizing.col_ix) else {
            return;
        };
        let width = (resizing.from_width + event.event.position.x - resizing.from_x)
            .clamp(column.min_width, column.max_width);
        if width != column.width {
            column.width = width;
            cx.notify();
        }
    }

    fn finish_resize(&mut self, cx: &mut Context<Self>) {
        if self.resizing.take().is_some() {
            self.widths_changed(cx);
        }
    }

    /// Tell the delegate which columns are in view, when they changed.
    fn note_visible_cols(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let viewport = self.horizontal_scroll_handle.bounds().size.width;
        let offset = -self.horizontal_scroll_handle.offset().x;
        let mut left = px(0.);
        let mut first = None;
        let mut end = 0;
        for ix in self.scrolling_cols().collect::<Vec<_>>() {
            let right = left + self.columns[ix].width;
            if viewport <= px(0.) || (right > offset && left < offset + viewport) {
                first.get_or_insert(ix);
                end = ix + 1;
            }
            left = right;
        }
        let cols = first.map_or(0..0, |first| first..end);
        if cols != self.visible_range.cols {
            self.visible_range.cols = cols.clone();
            self.delegate.visible_columns_changed(cols, window, cx);
        }
    }

    /// Tell the delegate which rows are in view, and ask for more near the end.
    fn note_visible_rows(
        &mut self,
        rows: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let count = self.delegate.rows_count(cx);
        let rows = rows.start.min(count)..rows.end.min(count);
        if rows != self.visible_range.rows {
            self.visible_range.rows = rows.clone();
            self.delegate.visible_rows_changed(rows.clone(), window, cx);
        }
        let near_end = rows.end + self.delegate.load_more_threshold() >= count;
        if near_end && self.delegate.has_more(cx) && !self.delegate.loading(cx) {
            if !self.loading_more {
                self.loading_more = true;
                self.delegate.load_more(window, cx);
            }
        } else {
            self.loading_more = false;
        }
    }

    fn render_sort_mark(&self, col_ix: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.sortable {
            return None;
        }
        let sort = self.sort_of(col_ix)?;
        let theme = cx.theme();
        let (glyph, tone) = match sort {
            ColumnSort::Ascending => (IconName::ChevronUp, theme.ink()),
            ColumnSort::Descending => (IconName::ChevronDown, theme.ink()),
            ColumnSort::Default => (IconName::Sort, theme.muted()),
        };
        Some(
            div()
                .id(("table-sort", col_ix))
                .flex_shrink_0()
                .p(unit(2.))
                .cursor_pointer()
                .child(svg().path(glyph.path()).size(unit(12.)).text_color(tone))
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    this.perform_sort(col_ix, event.modifiers().shift, window, cx);
                }))
                .into_any_element(),
        )
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let entity_id = cx.entity_id();
        let column = self.columns[col_ix].clone();
        let room = self.paddings(col_ix);
        let selected = self.selection == TableSelection::Column(col_ix);
        let selectable = self.col_selectable && column.selectable;
        let movable = self.col_movable && column.movable && self.is_fixed(&column).is_none();
        let resizable = self.col_resizable && column.resizable;
        let theme = *cx.theme();
        let bg = self.delegate.th_bg(col_ix, cx);
        let (content, sort) = making(selected, cx, |cx| {
            let content = self
                .delegate
                .render_th(col_ix, window, cx)
                .into_any_element();
            (content, self.render_sort_mark(col_ix, cx))
        });
        let th = div()
            .id(("table-th", col_ix))
            .debug_selector(move || format!("table-th-{col_ix}"))
            .role(Role::ColumnHeader)
            .aria_column_index(col_ix + 1)
            .aria_label(column.name.clone())
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .gap(unit(4.))
            .w(column.width)
            .h_full()
            .flex_shrink_0()
            .pl(room.left)
            .pr(room.right)
            .overflow_hidden()
            .when_some(bg, gpui::Styled::bg)
            .when(selected, |th| {
                th.tone(Tone::OnPlate, &theme)
                    .child(chosen_plate(Radius::Key, 0., theme.plate()))
            })
            .when(
                column.align == TextAlign::Center,
                gpui::Styled::justify_center,
            )
            .when(column.align == TextAlign::Right, gpui::Styled::justify_end)
            // The name stands over the values: at the end of its column where they do.
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_align(column.align)
                    .child(content),
            )
            .children(sort)
            .when(selectable, |th| {
                th.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.select_col(col_ix, cx);
                }))
            })
            .when(movable, |th| {
                let drag = DragColumn {
                    entity_id,
                    name: column.name.clone(),
                    width: column.width,
                    col_ix,
                };
                th.on_drag(drag, |drag, _, _, cx| {
                    cx.stop_propagation();
                    cx.new(|_| drag.clone())
                })
                .drag_over::<DragColumn>(move |style, drag, _, _| {
                    if drag.entity_id == entity_id && drag.col_ix != col_ix {
                        style.border_l_2().border_color(theme.ring())
                    } else {
                        style
                    }
                })
                .on_drop(cx.listener(
                    move |this, drag: &DragColumn, window, cx| {
                        if drag.entity_id == cx.entity_id() {
                            this.move_column(drag.col_ix, col_ix, window, cx);
                        }
                    },
                ))
            })
            .when(resizable, |th| {
                th.child(
                    div()
                        .id(("table-resize", col_ix))
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(RESIZE_HANDLE_WIDTH)
                        .cursor_col_resize()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                if let Some(width) = this.col_width(col_ix) {
                                    this.resizing = Some(Resizing {
                                        col_ix,
                                        from_x: event.position.x,
                                        from_width: width,
                                    });
                                }
                            }),
                        )
                        .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            if event.click_count() > 1 {
                                this.resizing = None;
                                this.fit_col(col_ix, window, cx);
                            }
                        }))
                        .on_drag(ResizeColumn(entity_id), |drag, _, _, cx| {
                            cx.stop_propagation();
                            cx.new(|_| drag.clone())
                        }),
                )
            });
        turned(selected, th)
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let column = &self.columns[col_ix];
        let width = column.width;
        let align = column.align;
        let selectable = self.cell_selectable && column.selectable;
        let room = self.paddings(col_ix);
        let theme = *cx.theme();
        let selected_col = self.selection == TableSelection::Column(col_ix);
        let selected = self.selection == TableSelection::Cell(row_ix, col_ix);
        let right_clicked = self.right_clicked_cell == Some((row_ix, col_ix));
        let label = self.delegate.cell_label(row_ix, col_ix, cx);
        let content = making(selected, cx, |cx| {
            self.delegate
                .render_td(row_ix, col_ix, window, cx)
                .into_any_element()
        });
        let td = div()
            .id(("table-td", row_ix * self.columns.len() + col_ix))
            .debug_selector(move || format!("table-td-{row_ix}-{col_ix}"))
            .role(Role::Cell)
            .aria_column_index(col_ix + 1)
            .when_some(label, gpui::StatefulInteractiveElement::aria_label)
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .w(width)
            .h_full()
            .flex_shrink_0()
            .pl(room.left)
            .pr(room.right)
            .pt(room.top)
            .pb(room.bottom)
            .overflow_hidden()
            .when(align == TextAlign::Center, gpui::Styled::justify_center)
            .when(align == TextAlign::Right, gpui::Styled::justify_end)
            .when(selected_col, |td| td.fill(Fill::Panel2, &theme))
            .when(selected, |td| {
                td.tone(Tone::OnPlate, &theme)
                    .child(chosen_plate(Radius::Key, 0., theme.plate()))
            })
            .when(right_clicked && !selected, |td| {
                td.rule(Side::Around, Tone::Hair, &theme)
            })
            .child(content)
            .when(selectable, |td| {
                td.on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.on_cell_click(row_ix, col_ix, event, cx);
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        this.right_clicked_cell = Some((row_ix, col_ix));
                        cx.emit(TableEvent::RightClickedCell(row_ix, col_ix));
                    }),
                )
            });
        turned(selected, td)
    }

    /// The cells of a row in their three places: those fixed at the start, those that scroll, shifted by the scroll
    /// across, and those fixed at the end.
    fn lay_out_row(
        &self,
        row_header: Option<AnyElement>,
        mut cells: Vec<Option<AnyElement>>,
        last: AnyElement,
        scrolls_itself: Option<AnyElement>,
        hair: gpui::Hsla,
    ) -> Vec<AnyElement> {
        let offset = self.horizontal_scroll_handle.offset().x;
        let mut take = |ix: usize| cells.get_mut(ix).and_then(Option::take);
        let left: Vec<_> = self
            .cols_fixed(ColumnFixed::Left)
            .filter_map(&mut take)
            .collect();
        let middle: Vec<_> = self.scrolling_cols().filter_map(&mut take).collect();
        let right: Vec<_> = self
            .cols_fixed(ColumnFixed::Right)
            .filter_map(&mut take)
            .collect();
        let border = self.options.fixed_cols_border.then_some(hair);
        let mut row = Vec::new();
        row.extend(row_header);
        if !left.is_empty() {
            row.push(
                div()
                    .flex()
                    .flex_row()
                    .flex_shrink_0()
                    .h_full()
                    .when_some(border, |part, hair| part.border_r_1().border_color(hair))
                    .children(left)
                    .into_any_element(),
            );
        }
        row.push(match scrolls_itself {
            Some(scroller) => scroller,
            None => div()
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_hidden()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .h_full()
                        .ml(offset)
                        .children(middle)
                        .child(last),
                )
                .into_any_element(),
        });
        if !right.is_empty() {
            row.push(
                div()
                    .flex()
                    .flex_row()
                    .flex_shrink_0()
                    .h_full()
                    .when_some(border, |part, hair| part.border_l_1().border_color(hair))
                    .children(right)
                    .into_any_element(),
            );
        }
        row
    }

    fn render_header(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = *cx.theme();
        let height = self
            .options
            .header_row_height
            .unwrap_or_else(|| self.row_height());
        let ths: Vec<_> = (0..self.columns.len())
            .map(|ix| Some(self.render_th(ix, window, cx)))
            .collect();
        let mut ths = ths;
        let middle: Vec<_> = self
            .scrolling_cols()
            .collect::<Vec<_>>()
            .into_iter()
            .filter_map(|ix| ths[ix].take())
            .collect();
        let last = self
            .delegate
            .render_last_empty_col(window, cx)
            .into_any_element();
        let scroller = div()
            .id("table-head-scroll")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_x_scroll()
            .track_scroll(&self.horizontal_scroll_handle)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .h_full()
                    .children(middle)
                    .child(last),
            )
            .into_any_element();
        let row_header = self.has_row_header().then(|| {
            div()
                .w(ROW_HEADER_WIDTH)
                .h_full()
                .flex_shrink_0()
                .into_any_element()
        });
        let row = self.lay_out_row(
            row_header,
            ths,
            gpui::Empty.into_any_element(),
            Some(scroller),
            theme.hair(),
        );
        self.delegate
            .render_header(window, cx)
            .role(Role::Row)
            .aria_row_index(1)
            .flex()
            .flex_row()
            .w_full()
            .h(height)
            .flex_shrink_0()
            .step(Step::Label)
            .tone(Tone::Muted, &theme)
            .rule(Side::Bottom, Tone::Ink, &theme)
            .children(row)
            .into_any_element()
    }

    fn render_group_rows(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(levels) = self.delegate.group_headers(cx) else {
            return Vec::new();
        };
        let theme = *cx.theme();
        let height = self
            .options
            .header_row_height
            .unwrap_or_else(|| self.row_height());
        let offset = self.horizontal_scroll_handle.offset().x;
        let widths: Vec<Pixels> = self.columns.iter().map(|column| column.width).collect();
        levels
            .into_iter()
            .enumerate()
            .map(|(level, groups)| {
                let mut at = 0;
                let cells: Vec<_> = groups
                    .iter()
                    .map(|group| {
                        let end = (at + group.span).min(widths.len());
                        let width: Pixels = widths[at.min(end)..end].iter().copied().sum();
                        at = end;
                        self.delegate
                            .render_group_th(&group.label, group.span, width, window, cx)
                            .into_any_element()
                    })
                    .collect();
                div()
                    .id(("table-group", level))
                    .w_full()
                    .h(height)
                    .flex_shrink_0()
                    .overflow_hidden()
                    .step(Step::Label)
                    .tone(Tone::Muted, &theme)
                    .rule(Side::Bottom, Tone::Hair, &theme)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .h_full()
                            .ml(offset)
                            .when(self.has_row_header(), |row| {
                                row.child(div().w(ROW_HEADER_WIDTH).flex_shrink_0())
                            })
                            .children(cells),
                    )
                    .into_any_element()
            })
            .collect()
    }

    fn render_row(
        &mut self,
        row_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let outer = *cx.theme();
        let height = self.row_height();
        let selected = self.is_row_selected(row_ix, cx);
        // A chosen row turns over: it and its cells are made and drawn as they stand on the plate.
        let theme = if selected { outer.inverted() } else { outer };
        let right_clicked = self.right_clicked_row == Some(row_ix);
        let stripe = self.options.stripe && row_ix % 2 == 1;
        let (cells, last) = making(selected, cx, |cx| {
            let cells: Vec<_> = (0..self.columns.len())
                .map(|col_ix| Some(self.render_td(row_ix, col_ix, window, cx)))
                .collect();
            let last = self
                .delegate
                .render_last_empty_col(window, cx)
                .into_any_element();
            (cells, last)
        });
        let row_header = self.has_row_header().then(|| {
            div()
                .id(("table-row-header", row_ix))
                .w(ROW_HEADER_WIDTH)
                .h_full()
                .flex_shrink_0()
                .rule(Side::Right, Tone::Hair, &theme)
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    if this.is_multiple() && this.row_selectable {
                        this.focus_handle.focus(window, cx);
                        this.on_row_click(row_ix, event, cx);
                    } else if this.row_selectable {
                        this.select_row(row_ix, false, cx);
                    }
                }))
                .into_any_element()
        });
        let parts = self.lay_out_row(row_header, cells, last, None, theme.hair());
        let label = self.delegate.row_label(row_ix, cx);
        let panel = if stripe {
            theme.panel2()
        } else {
            theme.panel()
        };
        let tr = making(selected, cx, |cx| {
            self.delegate.render_tr(row_ix, window, cx)
        });
        let tr = tr
            .debug_selector(move || format!("table-row-{row_ix}"))
            .role(Role::Row)
            .aria_row_index(row_ix + 2)
            .when_some(label, gpui::StatefulInteractiveElement::aria_label)
            .aria_selected(selected)
            .flex()
            .flex_row()
            .w_full()
            .h(height)
            .flex_shrink_0()
            .map(|tr| {
                if selected {
                    // The line under the row keeps its room, with the plate over it.
                    tr.relative()
                        .tone(Tone::Ink, &theme)
                        .border_b(px(Stroke::Hair.px()))
                        .border_color(gpui::transparent_black())
                        .child(chosen_plate(Radius::Key, Stroke::Hair.px(), outer.plate()))
                } else {
                    tr.bg(panel)
                        .rule(Side::Bottom, Tone::Hair, &theme)
                        .hover(move |style| style.bg(theme.hover(panel)))
                }
            })
            .when(right_clicked && !selected, |tr| {
                tr.rule(Side::Around, Tone::Hair, &theme)
            })
            .children(parts)
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if this.is_multiple() && this.row_selectable {
                    this.focus_handle.focus(window, cx);
                }
                this.on_row_click(row_ix, event, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                    let col_ix = this
                        .right_clicked_cell
                        .filter(|(row, _)| *row == row_ix)
                        .map(|(_, col)| col);
                    this.on_right_click(row_ix, col_ix, cx);
                }),
            );
        turned(selected, tr)
    }

    fn render_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let rows_count = self.delegate.rows_count(cx);
        if self.delegate.loading(cx) {
            let size = self.options.size;
            return div()
                .flex_1()
                .w_full()
                .child(self.delegate.render_loading(size, window, cx))
                .into_any_element();
        }
        if rows_count == 0 {
            return div()
                .flex_1()
                .w_full()
                .child(self.delegate.render_empty(window, cx))
                .into_any_element();
        }
        let frozen = self.frozen_row_count(cx);
        let frozen_rows: Vec<_> = (0..frozen)
            .map(|ix| self.render_row(ix, window, cx))
            .collect();
        let entity = cx.entity();
        let mut rows = uniform_list(
            "table-rows",
            rows_count - frozen,
            cx.processor(move |this, range: Range<usize>, window, cx| {
                let range = range.start + frozen..range.end + frozen;
                this.note_visible_rows(range.clone(), window, cx);
                range
                    .map(|ix| this.render_row(ix, window, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .flex_1()
        .w_full()
        .track_scroll(&self.vertical_scroll_handle);
        rows.style().restrict_scroll_to_axis = Some(true);
        div()
            .id("table-body")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .children(frozen_rows)
            .child(rows)
            .on_scroll(cx.listener(Self::on_wheel))
            .context_menu(move |menu, window, cx| {
                entity.update(cx, |table, cx| match table.right_clicked_row {
                    Some(row_ix) => table.delegate.context_menu(row_ix, menu, window, cx),
                    None => menu,
                })
            })
            .into_any_element()
    }
}

impl<D: TableDelegate> Focusable for TableState<D> {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl<D: TableDelegate> EventEmitter<TableEvent> for TableState<D> {}

impl<D: TableDelegate> Render for TableState<D> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.columns.len() != self.delegate.columns_count(cx) {
            self.prepare_columns(cx);
        }
        self.rows_changed(false, cx);
        self.note_visible_cols(window, cx);
        let theme = *cx.theme();
        let groups = self.render_group_rows(window, cx);
        let header = self.render_header(window, cx);
        let body = self.render_body(window, cx);
        let visible = self.options.scrollbar_visible;
        let mode = self.options.scrollbar_mode;
        let ring = self.focus_ring && focus_visible(&self.focus_handle, window);
        div()
            .id("table-state")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden()
            .step(Step::Body)
            .children(groups)
            .child(header)
            .child(body)
            .on_drag_move(
                cx.listener(|this, event: &DragMoveEvent<ResizeColumn>, _, cx| {
                    this.on_resize_move(event, cx);
                }),
            )
            .on_drop(cx.listener(|this, _: &ResizeColumn, _, cx| this.finish_resize(cx)))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.finish_resize(cx)),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.finish_resize(cx)),
            )
            .when(visible.right, |table| {
                table.child(
                    Scrollbar::vertical(&self.vertical_scroll_handle)
                        .id("table-vertical-scrollbar")
                        .when_some(mode, Scrollbar::mode)
                        .viewport_from_layout(),
                )
            })
            .when(visible.bottom, |table| {
                table.child(
                    Scrollbar::horizontal(&*self.horizontal_scroll_handle)
                        .id("table-horizontal-scrollbar")
                        .when_some(mode, Scrollbar::mode),
                )
            })
            .when(ring, |table| {
                table.child(focus_ring(Radius::Key, theme.ring()))
            })
    }
}
