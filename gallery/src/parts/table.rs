//! The examples of [`Table`].

use gpui::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::table::{
    Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};
use saseon::{ActiveTheme as _, Sizable as _};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["table", "small"];

/// The keys the page lists: none, as a table takes no focus; a control in a cell does.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

/// Releases: version, date, what came and size.
const RELEASES: [(&str, &str, &str, &str); 4] = [
    ("0.6.0", "2026-12-16", "Forty parts", "1.2 MB"),
    ("0.5.0", "2026-11-30", "Dialogs", "1.1 MB"),
    ("0.4.0", "2026-11-02", "Notifications", "0.9 MB"),
    ("0.3.0", "2026-10-11", "The window", "0.8 MB"),
];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    let theme = *cx.theme();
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
    div().w(px(520.)).child(table).into_any_element()
}
