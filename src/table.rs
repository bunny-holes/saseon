//! Tables, as GPUI Kit's `table`: [`Table`], rows of cells under a header of column names, all drawn as given; and
//! [`DataTable`], many rows over a [`TableState`] the app's [`TableDelegate`] fills, drawn as they come into view, with
//! a selection, sorting and columns that resize and move.
//!
//! [`Table`] holds a [`TableHeader`], a [`TableBody`] and a [`TableFooter`], each of [`TableRow`]s of [`TableHead`]s or
//! [`TableCell`]s, and a [`TableCaption`] under them. Each part tells the ones in it their place and the table's size, so a
//! row knows its number and a cell its column; a screen reader reads it as a table, by row and column. The cells share
//! the width by their column spans, each at least 100 pixels wide. A cell's words given by `text` are what a screen
//! reader reads for it. It is drawn on the panel in the line language: the
//! column names muted over an ink rule, a hair between rows, the footer a step off the panel.
//!
//! ```
//! use saseon::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
//!
//! let table = Table::new()
//!     .accessibility_label("Releases")
//!     .child(TableHeader::new().child(
//!         TableRow::new()
//!             .child(TableHead::new().text("Version"))
//!             .child(TableHead::new().text_right().text("Date")),
//!     ))
//!     .child(TableBody::new().child(
//!         TableRow::new()
//!             .child(TableCell::new().text("0.6.0"))
//!             .child(TableCell::new().text_right().text("2026-12-16")),
//!     ));
//! # let _ = table;
//! ```

mod data_table;
mod delegate;
mod state;

pub use data_table::DataTable;
pub(crate) use data_table::init;
pub use delegate::TableDelegate;
pub use saseon_kit::table_column::{Column, ColumnFixed, ColumnGroup, ColumnSort};
pub use state::{TableEvent, TableSelection, TableState, TableVisibleRange};

use gpui::{
    AnyElement, App, Edges, ElementId, InteractiveElement as _, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, TextAlign,
    Window, div, prelude::FluentBuilder, px, relative,
};
use gpui_base::{LogicalStyledExt as _, StyledExt as _};
use saseon_kit::child_element::AnyChildElement;

use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{ChildElement, Sizable, component::Size};

/// The least width of a cell, times its column span.
const MIN_CELL_WIDTH: Pixels = px(100.);

/// The room inside a cell at each size: tight for a dense table, wide for a few rows to read.
fn cell_padding(size: Size) -> Edges<Pixels> {
    let (y, x) = match size {
        Size::XSmall => (2., 4.),
        Size::Small => (4., 8.),
        Size::Large => (12., 16.),
        Size::Medium | Size::Size(_) => (8., 12.),
    };
    Edges {
        top: px(y),
        bottom: px(y),
        left: px(x),
        right: px(x),
    }
}

/// Lays `children` out in order, each told its place and `size`.
fn placed(children: Vec<AnyChildElement>, size: Size) -> impl Iterator<Item = AnyElement> {
    children
        .into_iter()
        .enumerate()
        .map(move |(ix, child)| child.into_any(ix, size))
}

/// Builders shared by the parts that hold other parts.
macro_rules! holds_children {
    ($name:ident) => {
        impl $name {
            /// Put `child` after the ones it has.
            #[must_use]
            pub fn child(mut self, child: impl ChildElement + 'static) -> Self {
                self.children.push(AnyChildElement::new(child));
                self
            }

            /// Put `children` after the ones it has.
            #[must_use]
            pub fn children<E: ChildElement + 'static>(
                mut self,
                children: impl IntoIterator<Item = E>,
            ) -> Self {
                self.children
                    .extend(children.into_iter().map(AnyChildElement::new));
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        /// The size of its cells' room, handed on to every part in it.
        impl Sizable for $name {
            fn with_size(mut self, size: impl Into<Size>) -> Self {
                self.size = size.into();
                self
            }
        }

        impl ChildElement for $name {
            fn with_ix(mut self, ix: usize) -> Self {
                self.ix = ix;
                self
            }
        }
    };
}

/// A table of rows and columns, without scrolling or a state: what is given is drawn. Its size ([`Sizable`]) is
/// handed to every part in it.
#[derive(IntoElement)]
pub struct Table {
    id: Option<ElementId>,
    ix: usize,
    style: StyleRefinement,
    children: Vec<AnyChildElement>,
    size: Size,
    accessibility_label: Option<SharedString>,
}

impl Table {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            ix: 0,
            style: StyleRefinement::default(),
            children: Vec::new(),
            size: Size::default(),
            accessibility_label: None,
        }
    }

    /// Who it is, for two tables side by side; one is named by its place among its siblings otherwise.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// What a screen reader reads for the table; a [`TableCaption`] is not read as its name.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Default for Table {
    fn default() -> Self {
        Self::new()
    }
}

holds_children!(Table);

impl RenderOnce for Table {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let id = self.id.unwrap_or_else(|| ("table", self.ix).into());
        gpui_base::Table::new(id)
            .when_some(self.accessibility_label, |table, label| {
                table.accessibility_label(label)
            })
            .w_full()
            .overflow_hidden()
            .fill(Fill::Panel, theme)
            .step(Step::Body)
            .refine_style(&self.style)
            .children(placed(self.children, self.size))
    }
}

/// The rows of column names over a [`Table`]'s body: muted labels over an ink rule.
#[derive(IntoElement)]
pub struct TableHeader {
    ix: usize,
    style: StyleRefinement,
    children: Vec<AnyChildElement>,
    size: Size,
}

impl TableHeader {
    /// An empty header.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ix: 0,
            style: StyleRefinement::default(),
            children: Vec::new(),
            size: Size::default(),
        }
    }
}

impl Default for TableHeader {
    fn default() -> Self {
        Self::new()
    }
}

holds_children!(TableHeader);

impl RenderOnce for TableHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        gpui_base::TableHeader::new(("table-header", self.ix))
            .w_full()
            .step(Step::Label)
            .tone(Tone::Muted, theme)
            .rule(Side::Bottom, Tone::Ink, theme)
            .refine_style(&self.style)
            .children(placed(self.children, self.size))
    }
}

/// The rows of a [`Table`].
#[derive(IntoElement)]
pub struct TableBody {
    ix: usize,
    style: StyleRefinement,
    children: Vec<AnyChildElement>,
    size: Size,
}

impl TableBody {
    /// An empty body.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ix: 0,
            style: StyleRefinement::default(),
            children: Vec::new(),
            size: Size::default(),
        }
    }
}

impl Default for TableBody {
    fn default() -> Self {
        Self::new()
    }
}

holds_children!(TableBody);

impl RenderOnce for TableBody {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        gpui_base::TableBody::new(("table-body", self.ix))
            .w_full()
            .text_color(cx.theme().ink())
            .refine_style(&self.style)
            .children(placed(self.children, self.size))
    }
}

/// The rows under a [`Table`]'s body, a total for one: a step off the panel, under a hair.
#[derive(IntoElement)]
pub struct TableFooter {
    ix: usize,
    style: StyleRefinement,
    children: Vec<AnyChildElement>,
    size: Size,
}

impl TableFooter {
    /// An empty footer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ix: 0,
            style: StyleRefinement::default(),
            children: Vec::new(),
            size: Size::default(),
        }
    }
}

impl Default for TableFooter {
    fn default() -> Self {
        Self::new()
    }
}

holds_children!(TableFooter);

impl RenderOnce for TableFooter {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .id(("table-footer", self.ix))
            .w_full()
            .fill(Fill::Panel2, theme)
            .rule(Side::Top, Tone::Hair, theme)
            .step(Step::Strong)
            .refine_style(&self.style)
            .children(placed(self.children, self.size))
    }
}

/// A row of a [`Table`], with a hair over it but for the first; a screen reader reads its number.
#[derive(IntoElement)]
pub struct TableRow {
    id: Option<ElementId>,
    ix: usize,
    style: StyleRefinement,
    hover_style: Option<Box<StyleRefinement>>,
    children: Vec<AnyChildElement>,
    size: Size,
}

impl TableRow {
    /// An empty row.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            ix: 0,
            style: StyleRefinement::default(),
            hover_style: None,
            children: Vec::new(),
            size: Size::default(),
        }
    }

    /// The style the row takes while the pointer is over it: `.hover(|style| style.bg(theme.panel2()))`.
    #[must_use]
    pub fn hover(mut self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.hover_style = Some(Box::new(f(StyleRefinement::default())));
        self
    }

    /// Who it is, so what is kept inside it (an open popover) stays with it when the rows are sorted again; it is
    /// named by its place otherwise.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Default for TableRow {
    fn default() -> Self {
        Self::new()
    }
}

holds_children!(TableRow);

impl RenderOnce for TableRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let selector = self.id.as_ref().map(ToString::to_string);
        let id = self.id.unwrap_or_else(|| ("table-row", self.ix).into());
        gpui_base::TableRow::new(id, self.ix + 1)
            .when_some(selector, |row, selector| {
                row.debug_selector(move || selector)
            })
            .w_full()
            .flex_row_dir(cx)
            .when(self.ix > 0, |row| row.rule(Side::Top, Tone::Hair, theme))
            .refine_style(&self.style)
            .when_some(self.hover_style, |row, style| row.hover(move |_| *style))
            .children(placed(self.children, self.size))
    }
}

/// How a cell sits in its row: its span, its alignment and its room.
struct Cell {
    ix: usize,
    label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    col_span: usize,
    align: TextAlign,
    size: Size,
}

impl Cell {
    fn new() -> Self {
        Self {
            ix: 0,
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
            col_span: 1,
            align: TextAlign::Left,
            size: Size::default(),
        }
    }

    /// Lays `base` out as a cell: as wide as its span of the row, at least [`MIN_CELL_WIDTH`] a column, its content
    /// aligned.
    fn lay_out<E: Styled + ParentElement + StatefulInteractiveElement + FluentBuilder>(
        self,
        base: E,
        cx: &App,
    ) -> E {
        let room = cell_padding(self.size);
        base.when_some(self.label, gpui::StatefulInteractiveElement::aria_label)
            .flex_row_dir(cx)
            .items_center()
            .when(self.style.size.width.is_none(), |cell| {
                cell.flex_shrink_1()
                    .flex_basis(relative(self.col_span as f32))
            })
            .min_w(MIN_CELL_WIDTH * self.col_span as f32)
            .px(room.left)
            .py(room.top)
            .when(self.align == TextAlign::Center, Styled::justify_center)
            .when(self.align == TextAlign::Right, Styled::justify_end)
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// Builders shared by the cells.
macro_rules! cell {
    ($name:ident) => {
        impl $name {
            /// An empty cell, one column wide, its content at the start.
            #[must_use]
            pub fn new() -> Self {
                Self(Cell::new())
            }

            /// Words in the cell, which a screen reader reads as the cell's: other content is drawn as it is given and
            /// read only if it reads itself (a control, a [`static_text`](crate::a11y::static_text)).
            #[must_use]
            pub fn text(mut self, text: impl Into<SharedString>) -> Self {
                let text = text.into();
                self.0.label = Some(text.clone());
                self.0.children.push(text.into_any_element());
                self
            }

            /// How many columns it spans, at least one.
            #[must_use]
            pub fn col_span(mut self, span: usize) -> Self {
                self.0.col_span = span.max(1);
                self
            }

            /// Its content in the middle.
            #[must_use]
            pub fn text_center(mut self) -> Self {
                self.0.align = TextAlign::Center;
                self
            }

            /// Its content at the end, as numbers stand.
            #[must_use]
            pub fn text_right(mut self) -> Self {
                self.0.align = TextAlign::Right;
                self
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.0.children.extend(elements);
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.0.style
            }
        }

        /// The room inside it.
        impl Sizable for $name {
            fn with_size(mut self, size: impl Into<Size>) -> Self {
                self.0.size = size.into();
                self
            }
        }

        impl ChildElement for $name {
            fn with_ix(mut self, ix: usize) -> Self {
                self.0.ix = ix;
                self
            }
        }
    };
}

/// The name of a column, in a [`TableHeader`]'s row.
#[derive(IntoElement)]
pub struct TableHead(Cell);

cell!(TableHead);

impl RenderOnce for TableHead {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ix = self.0.ix;
        self.0
            .lay_out(gpui_base::TableHead::new(("table-head", ix), ix + 1), cx)
    }
}

/// A cell of a [`TableRow`].
#[derive(IntoElement)]
pub struct TableCell(Cell);

cell!(TableCell);

impl RenderOnce for TableCell {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ix = self.0.ix;
        self.0
            .lay_out(gpui_base::TableCell::new(("table-cell", ix), ix + 1), cx)
    }
}

/// A line under a [`Table`] that says what it holds: small, muted, in the middle.
#[derive(IntoElement)]
pub struct TableCaption {
    ix: usize,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    size: Size,
}

impl TableCaption {
    /// An empty caption.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ix: 0,
            style: StyleRefinement::default(),
            children: Vec::new(),
            size: Size::default(),
        }
    }
}

impl Default for TableCaption {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for TableCaption {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for TableCaption {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The room around it.
impl Sizable for TableCaption {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl ChildElement for TableCaption {
    fn with_ix(mut self, ix: usize) -> Self {
        self.ix = ix;
        self
    }
}

impl RenderOnce for TableCaption {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let room = cell_padding(self.size);
        gpui_base::TableCaption::new(("table-caption", self.ix))
            .w_full()
            .px(room.left)
            .py(room.top)
            .step(Step::Small)
            .tone(Tone::Muted, theme)
            .text_center()
            .refine_style(&self.style)
            .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            let release = |version: &'static str, date: &'static str, size: &'static str| {
                TableRow::new()
                    .id(version)
                    .hover(move |style| style.bg(theme.panel2()))
                    .child(TableCell::new().text(version))
                    .child(TableCell::new().text(date))
                    .child(TableCell::new().text_right().text(size))
            };
            div().size_full().p(px(8.)).bg(theme.ground()).child(
                Table::new()
                    .accessibility_label("Releases")
                    .child(
                        TableHeader::new().child(
                            TableRow::new()
                                .child(TableHead::new().text("Version"))
                                .child(TableHead::new().text("Date"))
                                .child(TableHead::new().text_right().text("Size")),
                        ),
                    )
                    .child(
                        TableBody::new()
                            .child(release("0.6.0", "2026-12-16", "1.2 MB"))
                            .child(release("0.5.0", "2026-11-30", "1.1 MB")),
                    )
                    .child(
                        TableFooter::new().child(
                            TableRow::new()
                                .child(TableCell::new().col_span(2).text("Total"))
                                .child(TableCell::new().text_right().text("2.3 MB")),
                        ),
                    )
                    .child(TableCaption::new().child("The last two releases.")),
            )
        }
    }

    crate::test::states!(|_, _| Probe, (360., 200.), ["0.6.0", "0.5.0"]);
}
