//! The examples of [`Table`].

use saseon::table::{
    Column, ColumnSort, DataTable, Table, TableBody, TableCaption, TableCell, TableDelegate,
    TableFooter, TableHead, TableHeader, TableRow, TableState,
};
use saseon::{ActiveTheme as _, Sizable as _};
use saseon::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _,
    SharedString, Styled as _, Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["table", "small", "data"];

/// The keys the page lists, for the data table, each with what it does by the name of its words; the tests below press
/// each. A table of plain rows takes no focus; a control in a cell does.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus"),
    ("Down Up", "next_item"),
    ("Home End", "to_the_ends"),
    ("Escape", "let_go"),
];

/// Releases: version, date, what came and size.
const RELEASES: [(&str, &str, &str, &str); 4] = [
    ("0.6.0", "2026-12-16", "Forty parts", "1.2 MB"),
    ("0.5.0", "2026-11-30", "Dialogs", "1.1 MB"),
    ("0.4.0", "2026-11-02", "Notifications", "0.9 MB"),
    ("0.3.0", "2026-10-11", "The window", "0.8 MB"),
];

/// Every release of a year, for the data table: drawn as they come into view, sorted by their version.
struct Releases {
    minors: Vec<usize>,
}

impl Releases {
    fn cell(&self, row_ix: usize, col_ix: usize) -> Option<SharedString> {
        let minor = *self.minors.get(row_ix)?;
        Some(match col_ix {
            0 => format!("0.{minor}.0").into(),
            1 => format!("2026-{:02}-{:02}", minor % 12 + 1, minor % 28 + 1).into(),
            _ => format!("{}.{} MB", 1 + minor / 10, minor % 10).into(),
        })
    }
}

impl TableDelegate for Releases {
    fn columns_count(&self, _: &App) -> usize {
        3
    }

    fn rows_count(&self, _: &App) -> usize {
        self.minors.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        match col_ix {
            0 => Column::new("version", "Version")
                .width(px(140.))
                .descending(),
            1 => Column::new("date", "Date").width(px(160.)),
            _ => Column::new("size", "Size").width(px(120.)).text_right(),
        }
    }

    fn perform_sort(
        &mut self,
        _: usize,
        sort: ColumnSort,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        if sort == ColumnSort::Ascending {
            self.minors.sort_unstable();
        } else {
            self.minors.sort_unstable_by(|a, b| b.cmp(a));
        }
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        self.cell(row_ix, col_ix).unwrap_or_default()
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, _: &App) -> Option<SharedString> {
        self.cell(row_ix, col_ix)
    }
}

/// The data table's state, made the first time it is drawn: it needs the window.
pub(super) fn prepare(example: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if example != "data" || demo.held.is_some() {
        return;
    }
    let releases = Releases {
        minors: (1..=60).rev().collect(),
    };
    let state: Entity<TableState<Releases>> = cx.new(|cx| {
        let mut state = TableState::new(releases, window, cx);
        state.set_selected_row(1, cx);
        state
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let theme = *cx.theme();
    if example == "data" {
        let Some(state) = demo
            .held
            .clone()
            .and_then(|held| held.downcast::<TableState<Releases>>().ok())
        else {
            return div().into_any_element();
        };
        return div()
            .w_full()
            .max_w(px(440.))
            .h(px(280.))
            .child(
                DataTable::new(&state)
                    .accessibility_label("Every release")
                    .stripe(true),
            )
            .into_any_element();
    }
    let rows = RELEASES.map(|(version, date, what, size)| {
        TableRow::new()
            .id(version)
            .hover(move |style| style.bg(theme.panel2()))
            .child(TableCell::new().text(version))
            .child(TableCell::new().text(date))
            .child(TableCell::new().text(what))
            .child(TableCell::new().text_right().text(size))
    });
    let table = Table::new()
        .accessibility_label("Releases")
        .child(
            TableHeader::new().child(
                TableRow::new()
                    .child(TableHead::new().text("Version"))
                    .child(TableHead::new().text("Date"))
                    .child(TableHead::new().text("What came"))
                    .child(TableHead::new().text_right().text("Size")),
            ),
        )
        .child(TableBody::new().children(rows));
    let table = if example == "small" {
        table.small()
    } else {
        table
            .child(
                TableFooter::new().child(
                    TableRow::new()
                        .child(TableCell::new().col_span(3).text("Total"))
                        .child(TableCell::new().text_right().text("4.0 MB")),
                ),
            )
            .child(TableCaption::new().child("The last four releases."))
    };
    div()
        .w_full()
        .max_w(px(520.))
        .child(table)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open, reaches_nothing};

    #[saseon::test]
    fn plain_rows_take_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Table, "table");
        assert!(reaches_nothing(&mut window));
    }

    #[saseon::test]
    fn the_keys_go_along_the_data_tables_rows(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Table, "data");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Every release").contains("focused"));
        // The second row is chosen: down to the third, and back up to the first.
        for key in ["down", "up", "up"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        assert!(line(&mut window, "0.60.0, 2026-01-05, 7.0 MB").contains("selected=true"));
        window.update(|window, cx| window.press("end", cx));
        window.update(|window, cx| window.press("home", cx));
        window.run_until_parked();
        assert!(line(&mut window, "0.60.0, 2026-01-05, 7.0 MB").contains("selected=true"));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(!line(&mut window, "0.60.0, 2026-01-05, 7.0 MB").contains("selected=true"));
    }
}
