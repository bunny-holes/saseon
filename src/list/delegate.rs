//! What a [`super::List`] asks its app: how many rows, each row's look, and what a choice does.

use gpui::{AnyElement, App, Context, IntoElement, SharedString, Task, Window};

use gpui_base::SelectionKey;

use super::ListState;
use crate::{IndexPath, Selectable};

/// The rows of a [`super::List`], as GPUI Kit's `ListDelegate` gives them: counted in sections, each drawn by the app
/// (a [`super::ListItem`], or anything [`Selectable`]), searched when the list has a search field, and told when a row
/// is chosen. By default the list measures one row, header and footer and draws the visible rows.
/// [`Self::variable_item_height`] opts into individual measurements.
pub trait ListDelegate: Sized + 'static {
    /// What a row is drawn as; the list marks the selected one with [`Selectable::selected`].
    type Item: Selectable + IntoElement;

    /// Narrow the rows to those `query` keeps, as the search field changes; an empty query keeps every one. The list
    /// waits for the task before it scrolls to the top; one that has nothing to wait for returns `Task::ready(())`.
    fn perform_search(
        &mut self,
        query: &str,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        let _ = (query, window, cx);
        Task::ready(())
    }

    /// How many sections there are, at least one; one unless told.
    fn sections_count(&self, cx: &App) -> usize {
        let _ = cx;
        1
    }

    /// How many rows `section` has. A section with none is not drawn, its header and footer neither.
    fn items_count(&self, section: usize, cx: &App) -> usize;

    /// Measure items at the list's actual width to accommodate wrapping and different
    /// heights. The viewport is measured first. The rest are measured in small batches.
    /// Section headers share a height, as do footers.
    fn variable_item_height(&self, _: &App) -> bool {
        false
    }

    /// A stable identity for each item so a multiple selection survives filtering.
    /// Supply every row with a distinct key, or return `None` for all rows to select by position.
    /// This is called while painting visible rows. A stored numeric ID avoids allocations.
    fn item_key(&self, _ix: IndexPath, _cx: &App) -> Option<SelectionKey> {
        None
    }

    /// Whether the item is unavailable to the pointer, keyboard and range selection.
    fn is_item_disabled(&self, _ix: IndexPath, _cx: &App) -> bool {
        false
    }

    /// The row at `ix`, or none to leave its place empty.
    fn render_item(
        &mut self,
        ix: IndexPath,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item>;

    /// What a screen reader reads for the row at `ix`; none unless told, when it reads what the row says.
    fn item_accessibility_label(&self, ix: IndexPath, cx: &App) -> Option<SharedString> {
        let _ = (ix, cx);
        None
    }

    /// The header over `section`, if it has one.
    fn render_section_header(
        &mut self,
        section: usize,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        let _ = (section, window, cx);
        None::<AnyElement>
    }

    /// The footer under `section`, if it has one.
    fn render_section_footer(
        &mut self,
        section: usize,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        let _ = (section, window, cx);
        None::<AnyElement>
    }

    /// What the list shows when it has no rows; a muted "Nothing found" unless told.
    fn render_empty(
        &mut self,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        let _ = (window, cx);
        "Nothing found"
    }

    /// What the list shows before anything has been asked of it, in place of its rows: the last search, say. None
    /// unless told, when it shows its rows.
    fn render_initial(
        &mut self,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<AnyElement> {
        let _ = (window, cx);
        None
    }

    /// Whether the rows are still coming, when the list shows [`Self::render_loading`] in their place.
    fn loading(&self, cx: &App) -> bool {
        let _ = cx;
        false
    }

    /// What the list shows while its rows are coming: three muted bars unless told.
    fn render_loading(
        &mut self,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        let _ = (window, cx);
        super::Loading
    }

    /// Keep the row selected, by the keys or the pointer: a step through the rows, not a choice yet.
    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    );

    /// The row a right press is on, or none once the press is over: where a context menu stands.
    fn set_right_clicked_index(
        &mut self,
        ix: Option<IndexPath>,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        let _ = (ix, window, cx);
    }

    /// The selected row is chosen: pressed, or Return pressed on it (`secondary` with the platform's command key).
    fn confirm(&mut self, secondary: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        let _ = (secondary, window, cx);
    }

    /// Escape was pressed on the list.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        let _ = (window, cx);
    }

    /// Whether more rows can be had, which [`Self::load_more`] asks for as the list nears its end.
    fn has_more(&self, cx: &App) -> bool {
        let _ = cx;
        false
    }

    /// How many entries (rows, headers and footers) from the end the list asks for more: 20 unless told. Fewer than
    /// the rows a first load gives.
    fn load_more_threshold(&self) -> usize {
        20
    }

    /// Fetch more rows: the list asks each time it is drawn near its end while [`Self::has_more`], so a delegate that
    /// is fetching already says so or keeps a lock.
    fn load_more(&mut self, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        let _ = (window, cx);
    }
}
