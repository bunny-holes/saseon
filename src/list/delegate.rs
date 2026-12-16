//! What a [`super::List`] asks its app: how many rows, each row's look, and what a choice does.

use gpui::{AnyElement, App, Context, IntoElement, SharedString, Task, Window};

use super::ListState;
use crate::{IndexPath, Selectable};

/// The rows of a [`super::List`], as GPUI Kit's `ListDelegate` gives them: counted in sections, each drawn by the app
/// (a [`super::ListItem`], or anything [`Selectable`]), searched when the list has a search field, and told when a row
/// is chosen. Every row is as tall as the others, and so is every header and every footer: the list measures one of each
/// and draws only the rows in view.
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

    /// Keep the row selected, by the keys or the pointer: a step through the rows, not a choice yet.
    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    );

    /// The selected row is chosen: pressed, or Return pressed on it (`secondary` with the platform's command key).
    fn confirm(&mut self, secondary: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        let _ = (secondary, window, cx);
    }

    /// Escape was pressed on the list.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        let _ = (window, cx);
    }
}
