// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/searchable_list/{change,delegate,vec}.rs
// and the match ranges of crates/component/src/label.rs.
// Changed by saseon: one file; a match is highlighted in the style of the `MatchHighlight` global, which saseon sets
// from its theme, where Kit read its own theme; an `as_slice` Clippy finds needless is gone; documented for
// `missing_docs`. Flat delegates identify themselves for GPUI's uniform list.

//! What a select or a combobox lists, as GPUI Kit has it: [`SearchableListItem`], [`SearchableListDelegate`],
//! [`SearchableVec`], [`SearchableGroup`] and [`SearchableListChange`].

use std::ops::Range;

use gpui::{
    AnyElement, App, FontWeight, Global, HighlightStyle, IntoElement, SharedString, StyledText,
    Task, Window,
};
use gpui_base::IndexPath;

/// How the words a search matched are drawn in a row: bold unless the app's design sets it.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatchHighlight(pub Option<HighlightStyle>);

impl Global for MatchHighlight {}

/// `text` with every case-insensitive occurrence of `query` drawn in the [`MatchHighlight`].
pub fn highlight_matches(text: SharedString, query: &str, cx: &App) -> StyledText {
    let style = cx
        .try_global::<MatchHighlight>()
        .and_then(|highlight| highlight.0)
        .unwrap_or(HighlightStyle {
            font_weight: Some(FontWeight::BOLD),
            ..HighlightStyle::default()
        });
    let highlights = match_ranges(&text, query)
        .into_iter()
        .map(|range| (range, style))
        .collect::<Vec<_>>();
    StyledText::new(text).with_highlights(highlights)
}

/// `text` lowercased, with the byte range in `text` of the character behind
/// every byte of the lowercase form.
///
/// Lowercasing is not byte-for-byte: `İ` becomes two characters and `ẞ` a
/// shorter one. Mapping the lowercased offsets back keeps a match range on
/// character boundaries.
fn lowercase_with_offsets(text: &str) -> (String, Vec<Range<usize>>) {
    let lower = text.to_lowercase();
    let mut offsets = Vec::with_capacity(lower.len());
    for (start, ch) in text.char_indices() {
        let range = start..start + ch.len_utf8();
        for lower_ch in ch.to_lowercase() {
            for _ in 0..lower_ch.len_utf8() {
                offsets.push(range.clone());
            }
        }
    }
    debug_assert_eq!(offsets.len(), lower.len());
    (lower, offsets)
}

/// The byte ranges of `text` covering each case-insensitive occurrence of
/// `query`, at whole characters and without overlaps.
pub fn match_ranges(text: &str, query: &str) -> Vec<Range<usize>> {
    let query = query.to_lowercase();
    let mut ranges = Vec::new();
    if query.is_empty() {
        return ranges;
    }

    let (lower, offsets) = lowercase_with_offsets(text);
    let mut search_start = 0;
    while let Some(pos) = lower[search_start..].find(&query) {
        let start = search_start + pos;
        let end = start + query.len();
        ranges.push(offsets[start].start..offsets[end - 1].end);

        // A match can end inside a character whose lowercase expands, so skip
        // the rest of that character and keep the ranges apart.
        search_start = end.max(start + 1);
        while search_start < lower.len() && offsets[search_start] == offsets[search_start - 1] {
            search_start += 1;
        }
    }

    ranges
}

/// A single, atomic selection change proposed by the mode-strategy for a user interaction.
///
/// Passed as a slice to [`SearchableListDelegate::on_will_change`], giving the delegate
/// a description of what the default strategy intends to do. The delegate may apply all,
/// some, or none of the changes by mutating the `selection` argument directly.
pub enum SearchableListChange {
    /// Select the item at the given index path.
    Select {
        /// The item to select.
        index: IndexPath,
    },
    /// Deselect the item at the given index path.
    Deselect {
        /// The item to deselect.
        index: IndexPath,
    },
}

/// An item that can appear in a searchable list (Select, ComboBox).
pub trait SearchableListItem: Clone {
    /// What the item stands for, which the app is given when it is chosen.
    type Value: Clone + PartialEq;

    /// Short display label shown in the dropdown row and in the trigger by default.
    ///
    /// This is also what assistive technology reads as the committed value, so
    /// it has to stand on its own as text even when [`Self::display_title`]
    /// draws something richer.
    fn title(&self) -> SharedString;

    /// Override the trigger display element (e.g. "Country (US)" instead of just "United States").
    ///
    /// Returns `None` to fall back to `title()`.
    ///
    /// This is presentation only. An element is not text, so the accessible
    /// value keeps reporting [`Self::title`]; if the two would read
    /// differently, put the meaning a listener needs in `title()`.
    fn display_title(&self) -> Option<AnyElement> {
        None
    }

    /// Render this item's row content inside the dropdown.
    ///
    /// Override to add icons, avatars, secondary text, etc.
    /// The default renders `title()`.
    fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.title()
    }

    /// Render this item's row content with the text matching `query`
    /// highlighted. Used instead of [`Self::render`] when the component
    /// enables `highlight_matches`.
    ///
    /// The default renders `title()` with every case-insensitive occurrence
    /// of `query` highlighted. Override it together with `render` to keep a
    /// custom row when highlighting is enabled.
    fn render_highlighted(&self, query: &str, _: &mut Window, cx: &mut App) -> impl IntoElement {
        highlight_matches(self.title(), query, cx)
    }

    /// The value that identifies this item.
    fn value(&self) -> &Self::Value;

    /// Whether this item matches the search query.
    ///
    /// Defaults to case-insensitive substring match on `title()`.
    fn matches(&self, query: &str) -> bool {
        self.title().to_lowercase().contains(&query.to_lowercase())
    }

    /// Whether this item should be shown as non-interactive (grayed-out, unclickable).
    fn disabled(&self) -> bool {
        false
    }
}

/// Provides data and search behaviour to a searchable list component.
pub trait SearchableListDelegate: Sized + 'static {
    /// An item of the list.
    type Item: SearchableListItem;

    /// Whether single-line items can use GPUI's uniform list. Delegates with headers or
    /// custom row heights keep the measured list by default.
    fn uniform_rows(&self) -> bool {
        false
    }

    /// Number of sections (groups) in the list.  Defaults to 1.
    fn sections_count(&self, _: &App) -> usize {
        1
    }

    /// Optional header element for the given section index.
    ///
    /// Deprecated: override [`render_section_header`] instead (provides `Window` + `App` access).
    #[deprecated]
    fn section(&self, _section: usize) -> Option<AnyElement> {
        None
    }

    /// Number of items in the given section.
    fn items_count(&self, section: usize) -> usize;

    /// Return a reference to the item at the given index path.
    fn item(&self, ix: IndexPath) -> Option<&Self::Item>;

    /// Find the index path of the item whose value equals `value`.
    fn position<V>(&self, _value: &V) -> Option<IndexPath>
    where
        Self::Item: SearchableListItem<Value = V>,
        V: PartialEq;

    /// Called when the search query changes.
    ///
    /// Implementations should filter or fetch items and may return an async `Task`.
    /// The `App` context allows spawning background work.
    fn perform_search(&mut self, _query: &str, _window: &mut Window, _cx: &mut App) -> Task<()> {
        Task::ready(())
    }

    // MARK: Rendering hooks

    /// Override the row content for the item at `ix`.
    ///
    /// When `Some(_)` is returned, the adapter suppresses its default `SearchableListItemElement`
    /// layout (including the automatic trailing check icon) — the returned element is rendered
    /// as-is. Return `None` to fall back to the standard rendering.
    ///
    /// `checked` is `true` when the item is in the current selection (as determined by
    /// `is_item_checked`), letting custom renderers show their own selection indicator.
    ///
    /// Replaces the `item_renderer` closure that was previously set on `SearchableListAdapter`.
    fn render_item(
        &self,
        _ix: IndexPath,
        _item: &Self::Item,
        _checked: bool,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Option<AnyElement> {
        None
    }

    /// Render the header element for the given section (full render access).
    ///
    /// When `Some(_)` is returned, it is rendered directly — the adapter's default div wrapper
    /// (padding, muted colour) is bypassed. Return `None` to fall back to the deprecated
    /// `section()` wrapped in the standard div (no visual change for existing delegates).
    fn render_section_header(
        &self,
        _section: usize,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Option<AnyElement> {
        None
    }

    // MARK: Item state hooks

    /// Whether the item at `ix` should be rendered as interactive.
    ///
    /// Default: `!item.disabled()`.
    fn is_item_enabled(&self, _ix: IndexPath, item: &Self::Item, _cx: &App) -> bool {
        !item.disabled()
    }

    /// Whether the item at `ix` should show a checkmark.
    ///
    /// `current_selection` is the slice of currently selected `(IndexPath, Item)` pairs.
    ///
    /// Default: checks whether the item's value is present in `current_selection`.
    fn is_item_checked(
        &self,
        _ix: IndexPath,
        item: &Self::Item,
        current_selection: &[(IndexPath, Self::Item)],
        _cx: &App,
    ) -> bool {
        current_selection
            .iter()
            .any(|(_, selected_item)| selected_item.value() == item.value())
    }

    // MARK: Lifecycle / selection hooks

    /// Called before a user-triggered selection change is committed.
    ///
    /// `selection` is the live selection vec — the delegate may freely mutate it: add items,
    /// remove items, reorder, or leave it unchanged to effectively veto the operation.
    ///
    /// `changes` is the slice of atomic changes the mode-strategy computed (e.g. Single
    /// replacement deselects all then selects one; Multi toggles the clicked item). The delegate
    /// is not required to apply them — they are informational. The default implementation applies
    /// every change in order.
    ///
    /// No `cx` is available: this hook runs synchronously during the item-click handler while
    /// the list entity is mutably borrowed. Side effects that need cx belong in `on_confirm`.
    fn on_will_change(
        &mut self,
        selection: &mut Vec<(IndexPath, Self::Item)>,
        changes: &[SearchableListChange],
    ) {
        for change in changes {
            match change {
                SearchableListChange::Select { index } => {
                    let Some(item) = self.item(*index) else {
                        continue;
                    };

                    if !selection
                        .iter()
                        .any(|(_, selected_item)| selected_item.value() == item.value())
                    {
                        selection.push((*index, item.clone()));
                    }
                }
                SearchableListChange::Deselect { index } => {
                    if let Some(item) = self.item(*index) {
                        let has_value = selection
                            .iter()
                            .any(|(_, selected_item)| selected_item.value() == item.value());

                        if has_value {
                            selection
                                .retain(|(_, selected_item)| selected_item.value() != item.value());
                            continue;
                        }
                    }

                    selection.retain(|(selected_ix, _)| selected_ix != index);
                }
            }
        }
    }

    /// Called when the dropdown/popover is committed (Escape, `close_on_select`, or explicit
    /// confirm). `final_selection` is the selection after the last committed change.
    fn on_confirm(&mut self, _final_selection: &[(IndexPath, Self::Item)]) {}
}

// MARK: Primitive impls

impl SearchableListItem for String {
    type Value = Self;

    fn title(&self) -> SharedString {
        SharedString::from(self.clone())
    }

    fn value(&self) -> &Self::Value {
        self
    }
}

impl SearchableListItem for SharedString {
    type Value = Self;

    fn title(&self) -> SharedString {
        self.clone()
    }

    fn value(&self) -> &Self::Value {
        self
    }
}

impl SearchableListItem for &'static str {
    type Value = Self;

    fn title(&self) -> SharedString {
        SharedString::from(*self)
    }

    fn value(&self) -> &Self::Value {
        self
    }
}

// MARK: Vec delegate

impl<T: SearchableListItem + 'static> SearchableListDelegate for Vec<T> {
    type Item = T;

    fn uniform_rows(&self) -> bool {
        true
    }

    fn items_count(&self, _: usize) -> usize {
        self.len()
    }

    fn item(&self, ix: IndexPath) -> Option<&Self::Item> {
        self.get(ix.row)
    }

    fn position<V>(&self, value: &V) -> Option<IndexPath>
    where
        Self::Item: SearchableListItem<Value = V>,
        V: PartialEq,
    {
        self.iter()
            .position(|v| v.value() == value)
            .map(|ix| IndexPath::default().row(ix))
    }
}

// MARK: SearchableVec

/// A vector of items that supports incremental filtering.
///
/// On each `perform_search` call the matched view is rebuilt by filtering the
/// full `items` list. Use this as a delegate when all data is already in memory.
#[derive(Debug, Clone)]
pub struct SearchableVec<T> {
    items: Vec<T>,
    matched: Vec<Matched>,
}

/// An entry of the filtered view, pointing into `SearchableVec::items`.
#[derive(Debug, Clone)]
struct Matched {
    ix: usize,
    /// The matched rows of a group, or `None` to keep every row.
    rows: Option<Vec<usize>>,
}

impl Matched {
    fn all(ix: usize) -> Self {
        Self { ix, rows: None }
    }

    /// The number of rows shown, out of `all` rows of the item.
    fn len(&self, all: usize) -> usize {
        self.rows.as_ref().map_or(all, Vec::len)
    }

    fn row(&self, row: usize) -> Option<usize> {
        match &self.rows {
            Some(rows) => rows.get(row).copied(),
            None => Some(row),
        }
    }
}

impl<T> SearchableVec<T> {
    fn from_items(items: Vec<T>) -> Self {
        Self {
            matched: (0..items.len()).map(Matched::all).collect(),
            items,
        }
    }

    fn matched_item(&self, ix: usize) -> Option<(&Matched, &T)> {
        let matched = self.matched.get(ix)?;
        Some((matched, self.items.get(matched.ix)?))
    }

    fn matched_items(&self) -> impl Iterator<Item = (&Matched, &T)> {
        self.matched
            .iter()
            .filter_map(|matched| Some((matched, self.items.get(matched.ix)?)))
    }
}

impl<T: Clone> SearchableVec<T> {
    /// Create a new `SearchableVec` from an initial list of items.
    pub fn new(items: impl Into<Vec<T>>) -> Self {
        Self::from_items(items.into())
    }

    /// Append an item to both the master list and the current filtered view.
    pub fn push(&mut self, item: T) {
        self.matched.push(Matched::all(self.items.len()));
        self.items.push(item);
    }
}

impl<T: SearchableListItem> From<Vec<T>> for SearchableVec<T> {
    fn from(items: Vec<T>) -> Self {
        Self::from_items(items)
    }
}

impl<I: SearchableListItem + 'static> SearchableListDelegate for SearchableVec<I> {
    type Item = I;

    fn uniform_rows(&self) -> bool {
        true
    }

    fn items_count(&self, _: usize) -> usize {
        self.matched.len()
    }

    fn item(&self, ix: IndexPath) -> Option<&Self::Item> {
        self.matched_item(ix.row).map(|(_, item)| item)
    }

    fn position<V>(&self, value: &V) -> Option<IndexPath>
    where
        Self::Item: SearchableListItem<Value = V>,
        V: PartialEq,
    {
        self.matched_items()
            .position(|(_, v)| v.value() == value)
            .map(|ix| IndexPath::default().row(ix))
    }

    fn perform_search(&mut self, query: &str, _: &mut Window, _: &mut App) -> Task<()> {
        self.matched = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.matches(query))
            .map(|(ix, _)| Matched::all(ix))
            .collect();

        Task::ready(())
    }
}

// MARK: SearchableGroup

/// A named group of items used for sectioned lists.
#[derive(Debug, Clone)]
pub struct SearchableGroup<I: SearchableListItem> {
    /// The group's title, its section's header.
    pub title: SharedString,
    /// The group's items.
    pub items: Vec<I>,
}

impl<I: SearchableListItem> SearchableGroup<I> {
    /// Create an empty group with the given section title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            items: vec![],
        }
    }

    /// Append a single item to this group.
    pub fn item(mut self, item: I) -> Self {
        self.items.push(item);
        self
    }

    /// Append multiple items to this group.
    pub fn items(mut self, items: impl IntoIterator<Item = I>) -> Self {
        self.items.extend(items);
        self
    }

    /// The rows matching `query`, or `None` when neither the title nor any
    /// row matches and the whole group is hidden.
    fn matched_rows(&self, query: &str) -> Option<Vec<usize>> {
        let rows: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.matches(query))
            .map(|(ix, _)| ix)
            .collect();

        let title_matches = self.title.to_lowercase().contains(&query.to_lowercase());
        if rows.is_empty() && !title_matches {
            return None;
        }

        // A section with no rows is not rendered at all, so a group kept only
        // by its title would be invisible. Show its rows instead.
        Some(if rows.is_empty() {
            (0..self.items.len()).collect()
        } else {
            rows
        })
    }
}

impl<I: SearchableListItem + 'static> SearchableListDelegate for SearchableVec<SearchableGroup<I>> {
    type Item = I;

    fn sections_count(&self, _: &App) -> usize {
        self.matched.len()
    }

    fn items_count(&self, section: usize) -> usize {
        self.matched_item(section)
            .map_or(0, |(matched, group)| matched.len(group.items.len()))
    }

    fn section(&self, section: usize) -> Option<gpui::AnyElement> {
        use gpui::IntoElement as _;

        let (_, group) = self.matched_item(section)?;
        Some(group.title.clone().into_any_element())
    }

    fn item(&self, ix: IndexPath) -> Option<&Self::Item> {
        let (matched, group) = self.matched_item(ix.section)?;

        group.items.get(matched.row(ix.row)?)
    }

    fn position<V>(&self, value: &V) -> Option<IndexPath>
    where
        Self::Item: SearchableListItem<Value = V>,
        V: PartialEq,
    {
        for (ix, (matched, group)) in self.matched_items().enumerate() {
            for row_ix in 0..matched.len(group.items.len()) {
                let item = matched.row(row_ix).and_then(|row| group.items.get(row));
                if item.is_some_and(|item| item.value() == value) {
                    return Some(IndexPath::default().section(ix).row(row_ix));
                }
            }
        }

        None
    }

    fn perform_search(&mut self, query: &str, _: &mut Window, _: &mut App) -> Task<()> {
        self.matched = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(ix, group)| {
                let rows = group.matched_rows(query)?;
                Some(Matched {
                    ix,
                    rows: Some(rows),
                })
            })
            .collect();

        Task::ready(())
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    fn test_searchable_vec_maps_matched_rows_to_items(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        cx.update(|window, cx| {
            let mut items = SearchableVec::new(vec!["Rust", "Go", "Ruby"]);
            _ = items.perform_search("ru", window, cx);
            assert_eq!(items.items_count(0), 2);
            assert_eq!(items.item(IndexPath::new(1)), Some(&"Ruby"));
            assert_eq!(items.position(&"Ruby"), Some(IndexPath::new(1)));
            assert_eq!(items.position(&"Go"), None);

            items.push("Rune");
            assert_eq!(items.item(IndexPath::new(2)), Some(&"Rune"));

            _ = items.perform_search("", window, cx);
            assert_eq!(items.items_count(0), 4);
        });
    }

    #[gpui::test]
    fn test_searchable_group_keeps_matched_rows(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        cx.update(|window, cx| {
            let mut groups = SearchableVec::new(vec![
                SearchableGroup::new("Fruits").items(["Apple", "Banana"]),
                SearchableGroup::new("Berries").items(["Blueberry", "Cranberry"]),
                SearchableGroup::new("Nuts").items(["Almond"]),
            ]);

            _ = groups.perform_search("cran", window, cx);
            assert_eq!(groups.sections_count(cx), 1);
            assert_eq!(groups.items_count(0), 1);
            assert_eq!(groups.item(IndexPath::new(0)), Some(&"Cranberry"));
            assert_eq!(groups.position(&"Cranberry"), Some(IndexPath::new(0)));
            assert_eq!(groups.position(&"Blueberry"), None);

            // A title match keeps the section, and the section's rows are
            // shown: a section with no rows is not rendered at all.
            _ = groups.perform_search("nuts", window, cx);
            assert_eq!(groups.sections_count(cx), 1);
            assert_eq!(groups.items_count(0), 1);

            _ = groups.perform_search("b", window, cx);
            assert_eq!(groups.sections_count(cx), 2);
            assert_eq!(groups.items_count(1), 2);
            assert_eq!(
                groups.position(&"Cranberry"),
                Some(IndexPath::new(1).section(1))
            );
        });
    }

    #[gpui::test]
    fn test_searchable_group_title_match_shows_its_rows(cx: &mut TestAppContext) {
        let cx = cx.add_empty_window();
        cx.update(|window, cx| {
            let mut groups = SearchableVec::new(vec![
                SearchableGroup::new("Fruits").items(["Apple", "Banana"]),
                SearchableGroup::new("Nuts").items(["Almond", "Walnut"]),
            ]);

            _ = groups.perform_search("nuts", window, cx);

            assert_eq!(groups.sections_count(cx), 1);
            assert_eq!(groups.items_count(0), 2);
            assert_eq!(groups.item(IndexPath::new(0)), Some(&"Almond"));
            assert_eq!(groups.item(IndexPath::new(1)), Some(&"Walnut"));
            assert_eq!(groups.position(&"Walnut"), Some(IndexPath::new(1)));
        });
    }
}
