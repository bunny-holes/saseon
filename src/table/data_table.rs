//! [`DataTable`]: a [`TableState`] drawn, as GPUI Kit's, with its keys.

use gpui::{
    App, Edges, Entity, Focusable as _, InteractiveElement as _, IntoElement, KeyBinding,
    ParentElement as _, Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _,
};
use gpui_base::actions::{
    Cancel, ExtendSelectionDown, ExtendSelectionPageDown, ExtendSelectionPageUp,
    ExtendSelectionToFirst, ExtendSelectionToLast, ExtendSelectionUp, SelectDown, SelectFirst,
    SelectLast, SelectNextColumn, SelectPageDown, SelectPageUp, SelectPrevColumn, SelectUp,
};

use super::{TableDelegate, TableState};
use crate::Sizable;
use crate::component::Size;
use crate::input::SelectAll;
use crate::scroll::ScrollbarMode;
use crate::styled::FocusableExt;
use crate::styled::{Side, ThemeStyled as _};
use crate::theme::{ActiveTheme as _, Fill, Tone};

/// The key context of a data table.
const CONTEXT: &str = "DataTable";

/// Binds a data table's keys: the arrows move the selection, Home and End go to the ends, the page keys a page, and
/// Escape clears it.
pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", Cancel, Some(CONTEXT)),
        KeyBinding::new("up", SelectUp, Some(CONTEXT)),
        KeyBinding::new("down", SelectDown, Some(CONTEXT)),
        KeyBinding::new("left", SelectPrevColumn, Some(CONTEXT)),
        KeyBinding::new("right", SelectNextColumn, Some(CONTEXT)),
        KeyBinding::new("home", SelectFirst, Some(CONTEXT)),
        KeyBinding::new("end", SelectLast, Some(CONTEXT)),
        KeyBinding::new("pageup", SelectPageUp, Some(CONTEXT)),
        KeyBinding::new("pagedown", SelectPageDown, Some(CONTEXT)),
        KeyBinding::new("shift-up", ExtendSelectionUp, Some(CONTEXT)),
        KeyBinding::new("shift-down", ExtendSelectionDown, Some(CONTEXT)),
        KeyBinding::new("shift-home", ExtendSelectionToFirst, Some(CONTEXT)),
        KeyBinding::new("shift-end", ExtendSelectionToLast, Some(CONTEXT)),
        KeyBinding::new("shift-pageup", ExtendSelectionPageUp, Some(CONTEXT)),
        KeyBinding::new("shift-pagedown", ExtendSelectionPageDown, Some(CONTEXT)),
        KeyBinding::new(
            if cx.platform_info().is_mac() {
                "cmd-a"
            } else {
                "ctrl-a"
            },
            SelectAll,
            Some(CONTEXT),
        ),
    ]);
}

/// How a [`DataTable`] is drawn, handed to its state each time it is.
#[derive(Clone, Copy)]
pub(super) struct TableOptions {
    pub(super) scrollbar_visible: Edges<bool>,
    pub(super) scrollbar_mode: Option<ScrollbarMode>,
    pub(super) stripe: bool,
    pub(super) bordered: bool,
    pub(super) fixed_cols_border: bool,
    pub(super) size: Size,
    pub(super) header_row_height: Option<Pixels>,
}

impl Default for TableOptions {
    fn default() -> Self {
        Self {
            scrollbar_visible: Edges::all(true),
            scrollbar_mode: None,
            stripe: false,
            bordered: true,
            fixed_cols_border: true,
            size: Size::default(),
            header_row_height: None,
        }
    }
}

/// A table of many rows over a [`TableState`], as GPUI Kit's `DataTable`: only the rows in view are drawn, the header
/// stays as they scroll, and the keys move the selection while it has the focus. On the panel in the line language:
/// the column names muted over an ink rule, a hair between rows; the row or the cell selected turned over, a plate cut
/// at its top right, and of a selected column its name, with its cells a step off the panel; edged with a hair unless
/// [`Self::bordered`] is off. A screen reader reads it as a table, or a grid when rows
/// or cells can be selected.
#[derive(IntoElement)]
pub struct DataTable<D: TableDelegate> {
    state: Entity<TableState<D>>,
    options: TableOptions,
    focus_ring_enabled: bool,
    accessibility_label: Option<SharedString>,
}

impl<D: TableDelegate> DataTable<D> {
    /// The table `state` holds.
    pub fn new(state: &Entity<TableState<D>>) -> Self {
        Self {
            state: state.clone(),
            options: TableOptions::default(),
            focus_ring_enabled: true,
            accessibility_label: None,
        }
    }

    /// What a screen reader reads for the table as a whole.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Fill every other row a step off the panel.
    #[must_use]
    pub fn stripe(mut self, stripe: bool) -> Self {
        self.options.stripe = stripe;
        self
    }

    /// Kit's bounce at the ends of the scroll. saseon's table stops at its ends: kept so Kit's code builds.
    #[must_use]
    pub fn scroll_bounce(self, _enabled: bool) -> Self {
        self
    }

    /// Edge the table with a hair; true by default.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.options.bordered = bordered;
        self
    }

    /// The height of the header's rows; a body row's by default.
    #[must_use]
    pub fn header_row_height(mut self, height: impl Into<Pixels>) -> Self {
        self.options.header_row_height = Some(height.into());
        self
    }

    /// A hair between the fixed columns and those that scroll; true by default.
    #[must_use]
    pub fn fixed_cols_border(mut self, fixed_cols_border: bool) -> Self {
        self.options.fixed_cols_border = fixed_cols_border;
        self
    }

    /// Whether the vertical and the horizontal scrollbar are drawn; both by default.
    #[must_use]
    pub fn scrollbar_visible(mut self, vertical: bool, horizontal: bool) -> Self {
        self.options.scrollbar_visible = Edges {
            right: vertical,
            bottom: horizontal,
            ..Default::default()
        };
        self
    }

    /// When the scrollbars show.
    #[must_use]
    pub fn scrollbar_mode(mut self, mode: ScrollbarMode) -> Self {
        self.options.scrollbar_mode = Some(mode);
        self
    }
}

/// The height of its rows and the room in its cells.
impl<D: TableDelegate> Sizable for DataTable<D> {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.options.size = size.into();
        self
    }
}

/// Whether the focus ring is drawn when the keys bring the focus to it; true by default.
impl<D: TableDelegate> FocusableExt for DataTable<D> {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl<D: TableDelegate> RenderOnce for DataTable<D> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = self.options;
        let ring = self.focus_ring_enabled;
        let focus_handle = self.state.focus_handle(cx);
        let (role, rows_count, columns_count, multiple) = self.state.update(cx, |state, cx| {
            state.options = options;
            state.focus_ring = ring;
            let role = if state.row_selectable || state.cell_selectable {
                gpui::Role::Grid
            } else {
                gpui::Role::Table
            };
            let delegate = state.delegate();
            (
                role,
                delegate.rows_count(cx),
                delegate.columns_count(cx),
                state.row_selectable && state.is_multiple(),
            )
        });
        let theme = cx.theme();
        div()
            .id("table")
            .debug_selector(|| "table".to_owned())
            .role(role)
            .when_some(self.accessibility_label, |table, label| {
                table.aria_label(label)
            })
            .aria_row_count(rows_count + 1)
            .aria_column_count(columns_count)
            .size_full()
            .key_context(CONTEXT)
            .track_focus(&focus_handle)
            .on_action(window.listener_for(&self.state, TableState::action_cancel))
            .on_action(window.listener_for(&self.state, TableState::action_select_next))
            .on_action(window.listener_for(&self.state, TableState::action_select_prev))
            .on_action(window.listener_for(&self.state, TableState::action_select_next_col))
            .on_action(window.listener_for(&self.state, TableState::action_select_prev_col))
            .on_action(window.listener_for(&self.state, TableState::action_select_first))
            .on_action(window.listener_for(&self.state, TableState::action_select_last))
            .on_action(window.listener_for(&self.state, TableState::action_select_page_up))
            .on_action(window.listener_for(&self.state, TableState::action_select_page_down))
            .when(multiple, |table| {
                table
                    .on_action(window.listener_for(
                        &self.state,
                        |this, _: &ExtendSelectionUp, _, cx| {
                            this.extend_rows(-1, cx);
                        },
                    ))
                    .on_action(window.listener_for(
                        &self.state,
                        |this, _: &ExtendSelectionDown, _, cx| {
                            this.extend_rows(1, cx);
                        },
                    ))
                    .on_action(window.listener_for(
                        &self.state,
                        |this, _: &ExtendSelectionToFirst, _, cx| {
                            this.extend_rows(isize::MIN, cx);
                        },
                    ))
                    .on_action(window.listener_for(
                        &self.state,
                        |this, _: &ExtendSelectionToLast, _, cx| {
                            this.extend_rows(isize::MAX, cx);
                        },
                    ))
                    .on_action(window.listener_for(
                        &self.state,
                        |this, _: &ExtendSelectionPageUp, _, cx| {
                            this.extend_rows(-this.page(), cx);
                        },
                    ))
                    .on_action(window.listener_for(
                        &self.state,
                        |this, _: &ExtendSelectionPageDown, _, cx| {
                            this.extend_rows(this.page(), cx);
                        },
                    ))
                    .on_action(
                        window.listener_for(&self.state, |this, _: &SelectAll, _, cx| {
                            this.select_all_rows(cx);
                        }),
                    )
            })
            .fill(Fill::Panel, theme)
            .when(options.bordered, |table| {
                table.rule(Side::Around, Tone::Hair, theme)
            })
            .child(self.state)
            .map(crate::a11y::brought_into_view)
            .map(|table| crate::a11y::multiselectable(multiple, table))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Entity, IntoElement, Modifiers, ParentElement as _, Render,
        SharedString, Styled as _, TestAppContext, VisualTestContext, Window, div, px,
    };

    use gpui::Focusable as _;
    use saseon_kit::test::TestWindowExt as _;

    use super::DataTable;
    use crate::table::{Column, ColumnSort, TableDelegate, TableEvent, TableSelection, TableState};
    use crate::theme::{ActiveTheme as _, Scheme, Theme, ThemeMode};

    /// Thirty releases, newest first: a version, a date and a word.
    struct Releases {
        rows: Vec<usize>,
        sorted: Vec<ColumnSort>,
    }

    impl TableDelegate for Releases {
        fn columns_count(&self, _: &gpui::App) -> usize {
            3
        }

        fn rows_count(&self, _: &gpui::App) -> usize {
            self.rows.len()
        }

        fn row_key(&self, row: usize, _: &gpui::App) -> Option<gpui_base::SelectionKey> {
            self.rows.get(row).map(|&id| (id as u64).into())
        }

        fn column(&self, col_ix: usize, _: &gpui::App) -> Column {
            match col_ix {
                0 => Column::new("version", "Version")
                    .width(px(90.))
                    .fixed_left()
                    .sortable(),
                1 => Column::new("date", "Date").width(px(110.)).text_right(),
                _ => Column::new("note", "Note").width(px(160.)),
            }
        }

        fn perform_sort(
            &mut self,
            _: usize,
            sort: ColumnSort,
            _: &mut Window,
            _: &mut Context<TableState<Self>>,
        ) {
            self.sorted.push(sort);
            match sort {
                ColumnSort::Ascending => self.rows.sort_unstable(),
                _ => self.rows.sort_unstable_by(|a, b| b.cmp(a)),
            }
        }

        fn fit_column(
            &mut self,
            _: usize,
            _: &mut Window,
            _: &mut Context<TableState<Self>>,
        ) -> Option<gpui::Pixels> {
            Some(px(140.))
        }

        fn render_td(
            &mut self,
            row_ix: usize,
            col_ix: usize,
            _: &mut Window,
            cx: &mut Context<TableState<Self>>,
        ) -> impl IntoElement {
            self.cell_label(row_ix, col_ix, cx).unwrap_or_default()
        }

        fn cell_label(&self, row_ix: usize, col_ix: usize, _: &gpui::App) -> Option<SharedString> {
            let minor = self.rows.get(row_ix)?;
            Some(match col_ix {
                0 => format!("0.{minor}.0").into(),
                1 => format!("2026-{:02}-01", minor % 12 + 1).into(),
                _ => "Notes".into(),
            })
        }

        fn cell_text(&self, row_ix: usize, col_ix: usize, cx: &gpui::App) -> String {
            self.cell_label(row_ix, col_ix, cx)
                .unwrap_or_default()
                .to_string()
        }
    }

    struct Probe {
        table: Entity<TableState<Releases>>,
        heard: Vec<TableEvent>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            Self::with_selection(false, window, cx)
        }

        fn with_selection(multiple: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
            let delegate = Releases {
                rows: (1..=30).rev().collect(),
                sorted: Vec::new(),
            };
            let table = cx.new(|cx| {
                TableState::new(delegate, window, cx)
                    .multiple(multiple)
                    .frozen_rows(1)
            });
            table.update(cx, |table, cx| table.set_selected_row(2, cx));
            cx.subscribe(&table, |probe, _, event: &TableEvent, _| {
                probe.heard.push(event.clone());
            })
            .detach();
            Self {
                table,
                heard: Vec::new(),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p(px(8.)).bg(cx.theme().ground()).child(
                div().h(px(220.)).child(
                    DataTable::new(&self.table)
                        .accessibility_label("Releases")
                        .stripe(true),
                ),
            )
        }
    }

    crate::test::states!(
        Probe::new,
        (320., 236.),
        [
            "table",
            "table-th-0",
            "table-th-1",
            "table-row-0",
            "table-row-2",
            "table-td-2-1"
        ]
    );

    fn opened(cx: &mut TestAppContext) -> (Entity<Probe>, VisualTestContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(320.), px(236.)));
        window.run_until_parked();
        (probe, window)
    }

    fn selection(probe: &Entity<Probe>, window: &VisualTestContext) -> TableSelection {
        probe.read_with(window, |probe, cx| probe.table.read(cx).selection())
    }

    #[gpui::test]
    fn the_keys_move_the_selection_and_escape_clears_it(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let table = probe.read_with(&window, |probe, _| probe.table.clone());
        window.update(|window, cx| table.read(cx).focus_handle(cx).focus(window, cx));
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("up", cx));
        window.run_until_parked();
        assert_eq!(selection(&probe, &window), TableSelection::Row(3));
        window.update(|window, cx| window.press("end", cx));
        window.run_until_parked();
        assert_eq!(selection(&probe, &window), TableSelection::Row(29));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert_eq!(
            selection(&probe, &window),
            TableSelection::Row(0),
            "it goes round"
        );
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert_eq!(selection(&probe, &window), TableSelection::None);
        let heard = probe.read_with(&window, |probe, _| probe.heard.clone());
        assert_eq!(
            heard,
            [
                TableEvent::SelectRow(3),
                TableEvent::SelectRow(4),
                TableEvent::SelectRow(3),
                TableEvent::SelectRow(29),
                TableEvent::SelectRow(0),
                TableEvent::ClearSelection,
            ]
        );
    }

    #[gpui::test]
    fn cells_are_chosen_by_the_pointer_and_moved_by_the_arrows(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let table = probe.read_with(&window, |probe, _| probe.table.clone());
        window.update(|_, cx| {
            table.update(cx, |table, cx| {
                table.cell_selectable = true;
                table.clear_selection(cx);
            });
        });
        window.run_until_parked();
        let cell = window.debug_bounds("table-td-3-1").expect("drawn").center();
        window.simulate_click(cell, Modifiers::none());
        window.run_until_parked();
        let TableSelection::Cell(row, col) = selection(&probe, &window) else {
            panic!("a cell is selected");
        };
        window.update(|window, cx| table.read(cx).focus_handle(cx).focus(window, cx));
        window.update(|window, cx| window.press("right", cx));
        window.run_until_parked();
        assert_eq!(
            selection(&probe, &window),
            TableSelection::Cell(row, col + 1)
        );
    }

    #[gpui::test]
    fn row_keys_survive_sort_filter_and_keyboard_ranges(cx: &mut TestAppContext) {
        let (probe, mut window) =
            crate::test::open(cx, |window, cx| Probe::with_selection(true, window, cx));
        window.simulate_resize(gpui::size(px(320.), px(236.)));
        window.run_until_parked();
        let table = probe.read_with(&window, |p, _| p.table.clone());
        let target = window
            .debug_bounds("table-row-0")
            .expect("frozen row")
            .center();
        window.simulate_click(target, Modifiers::shift());
        window.run_until_parked();
        let selected = |window: &VisualTestContext| {
            table.read_with(window, |state, cx| {
                let indices = state.selected_rows(cx);
                assert_eq!(indices.len(), state.selected_row_count(cx));
                indices
            })
        };
        assert_eq!(selected(&window), [0, 1, 2]);
        let tree = crate::test::a11y_tree(&mut window);
        assert_eq!(
            tree.lines()
                .filter(|line| line.contains("Row ") && line.contains("selected=true"))
                .count(),
            3,
            "{tree}"
        );
        assert!(crate::test::marks().contains("multiselectable"));
        table.update_in(&mut window, |state, window, cx| {
            state.perform_sort(0, false, window, cx);
            state.perform_sort(0, false, window, cx);
        });
        assert_eq!(selected(&window), [27, 28, 29]);
        assert_eq!(
            table.read_with(&window, |state, _| state.selected_row()),
            Some(29)
        );
        table.update_in(&mut window, |state, _, cx| {
            state.delegate_mut().rows.retain(|id| *id != 29);
            state.refresh(cx);
        });
        assert_eq!(selected(&window), [27, 28]);
        table.update_in(&mut window, |state, _, cx| {
            state.delegate_mut().rows.insert(28, 29);
            state.refresh(cx);
        });
        assert_eq!(selected(&window), [27, 28, 29]);
        window.simulate_keystrokes("shift-up");
        assert_eq!(selected(&window), [27, 28]);
        window.simulate_keystrokes("escape");
        assert_eq!(selected(&window), Vec::<usize>::new());
    }

    #[gpui::test]
    fn a_sortable_column_sorts_and_a_column_fits_and_writes_out(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let table = probe.read_with(&window, |probe, _| probe.table.clone());
        window.update(|window, cx| {
            table.update(cx, |table, cx| {
                table.perform_sort(0, false, window, cx);
                table.perform_sort(0, false, window, cx);
                assert!(table.fit_col(1, window, cx));
            });
        });
        window.run_until_parked();
        let (sorted, width, dump) = table.read_with(&window, |table, cx| {
            (
                table.delegate().sorted.clone(),
                table.col_width(1),
                table.dump_range(0..2, cx),
            )
        });
        assert_eq!(sorted, [ColumnSort::Descending, ColumnSort::Ascending]);
        // The content's 140px and the cell's room.
        assert!(width.is_some_and(|width| width > px(140.)));
        assert_eq!(dump.0, ["Version", "Date", "Note"]);
        assert_eq!(dump.1[0][0], "0.1.0");
        let heard = probe.read_with(&window, |probe, _| probe.heard.clone());
        assert!(
            matches!(heard.last(), Some(TableEvent::ColumnWidthsChanged(widths)) if widths.len() == 3)
        );
    }
}
