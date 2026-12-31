//! Names and what they hold, in pairs: the details of one thing.

use gpui::{
    AnyElement, App, Axis, DefiniteLength, Div, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, relative,
};

use crate::a11y::static_text;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Theme, Tone};
use crate::{Sizable, component::Size};

/// A name or what it holds, in a [`DescriptionList`]: words, which assistive technology reads, or any element.
pub enum DescriptionText {
    /// Words.
    String(SharedString),
    /// Anything drawn, which says itself.
    AnyElement(AnyElement),
}

impl From<&str> for DescriptionText {
    fn from(text: &str) -> Self {
        Self::String(SharedString::from(text.to_owned()))
    }
}

impl From<SharedString> for DescriptionText {
    fn from(text: SharedString) -> Self {
        Self::String(text)
    }
}

impl From<String> for DescriptionText {
    fn from(text: String) -> Self {
        Self::String(text.into())
    }
}

impl From<AnyElement> for DescriptionText {
    fn from(element: AnyElement) -> Self {
        Self::AnyElement(element)
    }
}

impl DescriptionText {
    /// The text drawn in `step` and `tone`, read by its words; an element as it is.
    fn draw(self, id: String, step: Step, tone: Tone, theme: &Theme) -> AnyElement {
        match self {
            Self::String(text) => static_text(
                ElementId::Name(id.into()),
                text.clone(),
                div().step(step).tone(tone, theme).child(text),
            )
            .into_any_element(),
            Self::AnyElement(element) => element,
        }
    }
}

/// One pair of a [`DescriptionList`], or a line across it.
pub enum DescriptionItem {
    /// A name and what it holds, taking `span` of the row's columns.
    Item {
        /// The name.
        label: DescriptionText,
        /// What it holds.
        value: DescriptionText,
        /// How many columns it takes.
        span: usize,
    },
    /// A line across the list.
    Separator,
}

impl DescriptionItem {
    /// A pair named `label`, holding nothing yet, one column wide.
    pub fn new(label: impl Into<DescriptionText>) -> Self {
        Self::Item {
            label: label.into(),
            value: "".into(),
            span: 1,
        }
    }

    /// What the pair holds.
    #[must_use]
    pub fn value(mut self, value: impl Into<DescriptionText>) -> Self {
        if let Self::Item { value: held, .. } = &mut self {
            *held = value.into();
        }
        self
    }

    /// How many columns the pair takes.
    #[must_use]
    pub fn span(mut self, span: usize) -> Self {
        if let Self::Item { span: taken, .. } = &mut self {
            *taken = span;
        }
        self
    }
}

/// GPUI Kit's `DescriptionList` in saseon's lines: pairs of a name, muted, and what it holds, in the ink, in rows of
/// [`Self::columns`]. Laid [`Self::horizontal`] (the default) each name stands at the left of its value,
/// [`Self::label_width`] wide; [`Self::vertical`], over it. [`Self::bordered`] edges the list and its rows with the hair
/// and fills the names beside their values with `panel2`. [`Self::strip`] puts every pair in one row, each as wide as it
/// is, a fact under its name, as along the top of an instrument panel. Sizable: the pairs' room grows with the size.
/// Assistive technology reads it as a list of terms, the names, and their definitions, the values, under ids made from where they
/// stand, so two lists in one box each stand in a box with an id of its own.
///
/// ```
/// use saseon::IntoElement;
/// use saseon::description_list::DescriptionList;
///
/// # fn view() -> impl IntoElement {
/// DescriptionList::new().columns(2).item("Name", "saseon", 1).item("Version", "0.6.0", 1)
/// # }
/// ```
#[derive(IntoElement)]
pub struct DescriptionList {
    items: Vec<DescriptionItem>,
    size: Option<Size>,
    layout: Layout,
    label_width: DefiniteLength,
    bordered: bool,
    columns: usize,
}

/// How the pairs stand.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Layout {
    /// In rows of columns, each name beside its value or over it.
    Rows(Axis),
    /// In one row, each as wide as it is.
    Strip,
}

impl Default for DescriptionList {
    fn default() -> Self {
        Self::new()
    }
}

impl DescriptionList {
    /// A list laid horizontally, one column, its names 120px wide.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            size: None,
            layout: Layout::Rows(Axis::Horizontal),
            label_width: px(120.).into(),
            bordered: false,
            columns: 1,
        }
    }

    /// A list with each name over its value.
    pub fn vertical() -> Self {
        Self::new().layout(Axis::Vertical)
    }

    /// A list with each name at the left of its value.
    pub fn horizontal() -> Self {
        Self::new().layout(Axis::Horizontal)
    }

    /// A list whose pairs stand in one row, each as wide as it is, a fact under its name: what stands along the top of a
    /// panel. Where the row is too long it goes on in another. [`Self::columns`] and a pair's span mean nothing in it, and
    /// a [`Self::separator`] is a line down between two pairs. At [`Size::Large`] the values are in the display face, to be
    /// read from across the room.
    pub fn strip() -> Self {
        Self {
            layout: Layout::Strip,
            ..Self::new()
        }
    }

    /// How wide the names are in a horizontal list.
    #[must_use]
    pub fn label_width(mut self, label_width: impl Into<DefiniteLength>) -> Self {
        self.label_width = label_width.into();
        self
    }

    /// Whether each name stands beside its value or over it.
    #[must_use]
    pub fn layout(mut self, layout: Axis) -> Self {
        self.layout = Layout::Rows(layout);
        self
    }

    /// Whether the list and its rows are edged with the hair.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// How many columns a row has.
    #[must_use]
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// Adds a pair named `label` holding `value`, taking `span` columns.
    #[must_use]
    pub fn item(
        self,
        label: impl Into<DescriptionText>,
        value: impl Into<DescriptionText>,
        span: usize,
    ) -> Self {
        self.child(DescriptionItem::new(label).value(value).span(span))
    }

    /// Adds a pair, or a line.
    #[must_use]
    pub fn child(mut self, child: impl Into<DescriptionItem>) -> Self {
        self.items.push(child.into());
        self
    }

    /// Adds pairs, in order.
    #[must_use]
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<DescriptionItem>>,
    ) -> Self {
        self.items.extend(children.into_iter().map(Into::into));
        self
    }

    /// Adds a line across the list.
    #[must_use]
    pub fn separator(mut self) -> Self {
        self.items.push(DescriptionItem::Separator);
        self
    }
}

impl Sizable for DescriptionList {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

/// The room in a cell of a list at `size`: between two rows, and at a cell's sides and its top and bottom.
const fn room(size: Size) -> (f32, f32, f32) {
    match size {
        Size::XSmall | Size::Small => (2., 4., 2.),
        Size::Large => (8., 12., 6.),
        Size::Medium | Size::Size(_) => (4., 8., 4.),
    }
}

/// How a pair is drawn: the steps of its name and of its value.
type Steps = (Step, Step);

/// The pair at `index`, its name and its value each with the role and the id it is read under.
fn pair(
    index: usize,
    label: DescriptionText,
    value: DescriptionText,
    (name_step, value_step): Steps,
    theme: &Theme,
) -> [Stateful<Div>; 2] {
    let label = label.draw(format!("label {index}"), name_step, Tone::Muted, theme);
    let value = value.draw(format!("value {index}"), value_step, Tone::Ink, theme);
    [
        div()
            .id(("term", index))
            .role(Role::Term)
            .flex_none()
            .child(label),
        div()
            .id(("definition", index))
            .role(Role::Definition)
            .min_w_0()
            .child(value),
    ]
}

impl DescriptionList {
    fn rows(self, axis: Axis, theme: &Theme) -> Vec<Div> {
        let (gap, pad_x, pad_y) = room(self.size.unwrap_or(Size::Medium));
        let bordered = self.bordered;
        let (pad_x, pad_y) = if bordered { (pad_x, pad_y) } else { (0., 0.) };
        let horizontal = axis == Axis::Horizontal;
        let columns = self.columns;
        let label_width = self.label_width;
        let spans: Vec<Option<usize>> = self
            .items
            .iter()
            .map(|item| match item {
                DescriptionItem::Item { span, .. } => Some(*span),
                DescriptionItem::Separator => None,
            })
            .collect();
        let rows = saseon_kit::description_list::rows(&spans, columns);
        let mut items: Vec<Option<DescriptionItem>> = self.items.into_iter().map(Some).collect();
        let count = rows.len();
        let mut cell = |(col, (index, span)): (usize, (usize, usize))| {
            let Some(item) = items.get_mut(index).and_then(Option::take) else {
                return div();
            };
            let DescriptionItem::Item { label, value, .. } = item else {
                // Between ruled rows a line would be one more of theirs: a band parts them.
                return if bordered {
                    div().flex_1().h(unit(gap)).fill(Fill::Panel2, theme)
                } else {
                    div().flex_1().my(unit(gap)).h(px(1.)).bg(theme.hair())
                };
            };
            let [name, value] = pair(index, label, value, (Step::Label, Step::Body), theme);
            div()
                .flex()
                .when(!horizontal, gpui::Styled::flex_col)
                .flex_1()
                .flex_basis(relative(span as f32 / columns as f32))
                .overflow_hidden()
                .when(bordered && col > 0, |cell| {
                    cell.border_l_1().border_color(theme.hair())
                })
                .child(
                    name.px(unit(pad_x))
                        .py(unit(pad_y))
                        .when(horizontal, |name| name.w(label_width))
                        .when(bordered && horizontal, |name| {
                            name.fill(Fill::Panel2, theme)
                                .tone(Tone::Muted, theme)
                                .border_r_1()
                                .border_color(theme.hair())
                        }),
                )
                .child(value.flex_1().px(unit(pad_x)).py(unit(pad_y)))
        };
        rows.into_iter()
            .enumerate()
            .map(|(row, cells)| {
                div()
                    .flex()
                    .flex_none()
                    .when(bordered && row + 1 < count, |line| {
                        line.border_b_1().border_color(theme.hair())
                    })
                    .children(cells.into_iter().enumerate().map(&mut cell))
            })
            .collect()
    }

    fn pairs_in_a_strip(self, theme: &Theme) -> Vec<Div> {
        let bordered = self.bordered;
        let (_, pad_x, pad_y) = room(self.size.unwrap_or(Size::Medium));
        let value_step = if self.size == Some(Size::Large) {
            Step::Heading
        } else {
            Step::Value
        };
        self.items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let DescriptionItem::Item { label, value, .. } = item else {
                    return div().w(px(1.)).flex_none().bg(theme.hair());
                };
                let [name, value] = pair(index, label, value, (Step::Mono, value_step), theme);
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .max_w_full()
                    .when(bordered, |cell| {
                        cell.px(unit(pad_x * 2.)).py(unit(pad_y * 2.))
                    })
                    .when(bordered && index > 0, |cell| {
                        cell.border_l_1().border_color(theme.hair())
                    })
                    .child(name)
                    .child(value)
            })
            .collect()
    }
}

impl RenderOnce for DescriptionList {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        if self.layout == Layout::Strip
            && self.size.is_none()
            && crate::styles::StyleSheet::current(cx)
                .instruments
                .large_strip
                == Some(true)
        {
            self.size = Some(Size::Large);
        }
        let bordered = self.bordered;
        let (gap, pad_x, _) = room(self.size.unwrap_or(Size::Medium));
        let list = div()
            .id("description-list")
            .role(Role::DescriptionList)
            .debug_selector(|| "description-list".to_owned())
            .flex()
            .w_full()
            .overflow_hidden()
            .when(bordered, |list| list.border_1().border_color(theme.hair()));
        match self.layout {
            Layout::Rows(axis) => list
                .flex_col()
                .when(!bordered, |list| list.gap(unit(gap * 2.)))
                .children(self.rows(axis, &theme)),
            Layout::Strip => list
                .flex_wrap()
                .when(!bordered, |list| {
                    list.gap_x(unit(pad_x * 3.)).gap_y(unit(gap * 2.))
                })
                .children(self.pairs_in_a_strip(&theme)),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let list = || {
                DescriptionList::new()
                    .columns(2)
                    .item("Name", "saseon", 1)
                    .item("Version", "0.6.0", 1)
                    .separator()
                    .item("Licence", "MIT OR Apache-2.0", 2)
            };
            div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .p(px(8.))
                .size_full()
                .bg(cx.theme().panel())
                .child(div().id("plain").child(list()))
                .child(
                    div()
                        .id("bordered")
                        .child(list().bordered(true).label_width(px(80.))),
                )
                .child(
                    DescriptionList::vertical()
                        .columns(2)
                        .with_size(Size::Small)
                        .item("Kind", "Library", 1)
                        .item("Since", "2026", 1),
                )
                .child(
                    div().id("strip").child(
                        DescriptionList::strip()
                            .item("Address", "192.168.0.12", 1)
                            .item("Port", "24800", 1)
                            .separator()
                            .item("Cipher", "ML-KEM", 1),
                    ),
                )
                .child(
                    div().id("bordered strip").child(
                        DescriptionList::strip()
                            .bordered(true)
                            .item("Address", "192.168.0.12", 1)
                            .item("Port", "24800", 1),
                    ),
                )
        }
    }

    crate::test::states!(|_, _| Probe, (480., 400.), ["description-list"]);
}
