//! [`TableDelegate`]: what a [`DataTable`](super::DataTable) asks of the app, as GPUI Kit's trait has it.

use std::ops::Range;

use gpui::{
    App, Background, Context, Div, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, SharedString, Stateful, Styled as _, Window, div,
};

use gpui_base::SelectionKey;

use super::{Column, ColumnGroup, ColumnSort, TableState};
use crate::component::Size;
use crate::icon::{Icon, IconName};
use crate::menu::PopupMenu;
use crate::theme::ActiveTheme as _;
use crate::{Sizable as _, h_flex};

/// The rows and columns of a [`DataTable`](super::DataTable) and how each is drawn, with GPUI Kit's methods and their
/// defaults: a table needs its counts, its columns and [`Self::render_td`]; the rest it may leave.
#[expect(
    unused_variables,
    reason = "the defaults leave what they are given, as Kit's do"
)]
pub trait TableDelegate: Sized + 'static {
    /// How many columns there are.
    fn columns_count(&self, cx: &App) -> usize;

    /// How many rows there are, under the header.
    fn rows_count(&self, cx: &App) -> usize;

    /// A stable identity for a row, so sorting and filtering can move it without losing selection.
    /// Return a distinct key for every row, or `None` for all rows to select by position.
    /// This is called while painting visible rows. A stored numeric ID avoids allocations.
    fn row_key(&self, _row_ix: usize, _cx: &App) -> Option<SelectionKey> {
        None
    }

    /// The column at `col_ix`, read when the table is made and at each [`TableState::refresh`].
    fn column(&self, col_ix: usize, cx: &App) -> Column;

    /// Order the rows by the column at `col_ix`, as `sort` says. Nothing by default.
    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
    }

    /// Order the rows by these column keys, the first the strongest, for a table with [`TableState::multi_sort`]; an
    /// empty slice is the rows' own order. Nothing by default.
    fn perform_multi_sort(
        &mut self,
        columns: &[(SharedString, ColumnSort)],
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
    }

    /// The width the content of the column at `col_ix` needs, its header with its sort mark included, when its edge is
    /// pressed twice; `None`, the default, leaves it. The table adds the cell's room and keeps it between the column's
    /// least and greatest width. It is called inside the table's own update, so it must not update the table.
    fn fit_column(
        &mut self,
        col_ix: usize,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> Option<Pixels> {
        None
    }

    /// The row the header's cells are drawn in.
    fn render_header(
        &mut self,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> Stateful<Div> {
        div().id("header")
    }

    /// The rows of groups over the header, the top one first; each group spans that many columns. None by default.
    fn group_headers(&self, cx: &App) -> Option<Vec<Vec<ColumnGroup>>> {
        None
    }

    /// A group's cell over the header, `width` wide, spanning `col_span` columns: its label, in the middle.
    fn render_group_th(
        &mut self,
        label: &SharedString,
        col_span: usize,
        width: Pixels,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        div()
            .w(width)
            .h_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .border_r_1()
            .border_color(cx.theme().hair())
            .child(label.clone())
    }

    /// A fill for the whole header cell of the column at `col_ix`; `None`, the default, leaves the header's.
    fn th_bg(&self, col_ix: usize, cx: &App) -> Option<Background> {
        None
    }

    /// What the header cell of the column at `col_ix` holds: the column's name by default.
    fn render_th(
        &mut self,
        col_ix: usize,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        div().w_full().child(self.column(col_ix, cx).name)
    }

    /// The row at `row_ix`, under the header, before its cells are put in it.
    fn render_tr(
        &mut self,
        row_ix: usize,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> Stateful<Div> {
        div().id(("row", row_ix))
    }

    /// The menu the right button opens over the row at `row_ix`: `menu` as it is by default, so no menu.
    fn context_menu(
        &mut self,
        row_ix: usize,
        menu: PopupMenu,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> PopupMenu {
        menu
    }

    /// What the cell at `row_ix` and `col_ix` holds.
    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement;

    /// What a screen reader reads for the cell at `row_ix` and `col_ix`, usually the words it draws: drawn text alone is
    /// not read. None by default.
    fn cell_label(&self, row_ix: usize, col_ix: usize, cx: &App) -> Option<SharedString> {
        None
    }

    /// What a screen reader reads for the row at `row_ix`: its cells' labels joined with commas by default, or none
    /// when no cell has one.
    fn row_label(&self, row_ix: usize, cx: &App) -> Option<SharedString> {
        let mut label = String::new();
        for text in (0..self.columns_count(cx))
            .filter_map(|col_ix| self.cell_label(row_ix, col_ix, cx))
            .filter(|text| !text.is_empty())
        {
            if !label.is_empty() {
                label.push_str(", ");
            }
            label.push_str(&text);
        }
        (!label.is_empty()).then(|| label.into())
    }

    /// Move the column at `col_ix` to `to_ix`, as the pointer dragged it. Nothing by default.
    fn move_column(
        &mut self,
        col_ix: usize,
        to_ix: usize,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
    }

    /// What the table shows with no rows: an empty tray, muted.
    fn render_empty(
        &mut self,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        h_flex()
            .size_full()
            .justify_center()
            .child(
                Icon::new(IconName::Inbox)
                    .id("table-empty")
                    .accessibility_label("No rows")
                    .large(),
            )
            .into_any_element()
    }

    /// Whether the rows are coming, so the table shows [`Self::render_loading`]. False by default.
    fn loading(&self, cx: &App) -> bool {
        false
    }

    /// What the table shows while its rows are coming, at the table's `size`: muted bars, as rows to be.
    fn render_loading(
        &mut self,
        size: Size,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        crate::list::Loading
    }

    /// Whether more rows can be asked for when the last ones come into view. False by default.
    fn has_more(&self, cx: &App) -> bool {
        false
    }

    /// How many rows from the end the view may come before [`Self::load_more`] is called: 20 by default.
    fn load_more_threshold(&self) -> usize {
        20
    }

    /// Ask for more rows. Called each time the view comes near the end while [`Self::has_more`] says so, so it must
    /// keep its own guard against asking twice.
    fn load_more(&mut self, window: &mut Window, cx: &mut Context<TableState<Self>>) {}

    /// What stands after the last column: a little room by default.
    fn render_last_empty_col(
        &mut self,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        h_flex().w_3().h_full().flex_shrink_0()
    }

    /// The rows in view changed to `visible_range` (frozen rows apart). Called often: keep it quick.
    fn visible_rows_changed(
        &mut self,
        visible_range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
    }

    /// The columns in view changed to `visible_range`. Called often: keep it quick.
    fn visible_columns_changed(
        &mut self,
        visible_range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
    }

    /// The words of the cell at `row_ix` and `col_ix` when the table is written out, as a CSV is: empty by default.
    fn cell_text(&self, row_ix: usize, col_ix: usize, cx: &App) -> String {
        String::new()
    }
}
