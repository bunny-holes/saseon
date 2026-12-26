//! Names and what they hold, in pairs: the details of one thing.

use gpui::{
    AnyElement, App, Axis, DefiniteLength, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, relative,
};

use crate::a11y::static_text;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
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
/// and fills the names beside their values with `panel2`. Sizable: the pairs' room grows with the size. Assistive
/// technology reads it as a list of terms, the names, and their definitions, the values, under ids made from where they
/// stand, so two lists in one box each stand in a box with an id of its own.
///
/// ```
/// use gpui::IntoElement;
/// use saseon::description_list::DescriptionList;
///
/// # fn view() -> impl IntoElement {
/// DescriptionList::new().columns(2).item("Name", "saseon", 1).item("Version", "0.6.0", 1)
/// # }
/// ```
#[derive(IntoElement)]
pub struct DescriptionList {
    items: Vec<DescriptionItem>,
    size: Size,
    layout: Axis,
    label_width: DefiniteLength,
    bordered: bool,
    columns: usize,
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
            size: Size::Medium,
            layout: Axis::Horizontal,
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

    /// How wide the names are in a horizontal list.
    #[must_use]
    pub fn label_width(mut self, label_width: impl Into<DefiniteLength>) -> Self {
        self.label_width = label_width.into();
        self
    }

    /// Whether each name stands beside its value or over it.
    #[must_use]
    pub fn layout(mut self, layout: Axis) -> Self {
        self.layout = layout;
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
        self.size = size.into();
        self
    }
}

impl RenderOnce for DescriptionList {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (gap, pad_x, pad_y) = match self.size {
            Size::XSmall | Size::Small => (2., 4., 2.),
            Size::Large => (8., 12., 6.),
            Size::Medium | Size::Size(_) => (4., 8., 4.),
        };
        let bordered = self.bordered;
        let (pad_x, pad_y) = if bordered { (pad_x, pad_y) } else { (0., 0.) };
        let horizontal = self.layout == Axis::Horizontal;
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
        div()
            .id("description-list")
            .role(Role::DescriptionList)
            .debug_selector(|| "description-list".to_owned())
            .flex()
            .flex_col()
            .when(!bordered, |list| list.gap(px(gap * 2.)))
            .overflow_hidden()
            .when(bordered, |list| list.border_1().border_color(theme.hair()))
            .children(rows.into_iter().enumerate().map(|(row, cells)| {
                div()
                    .flex()
                    .when(bordered && row + 1 < count, |line| {
                        line.border_b_1().border_color(theme.hair())
                    })
                    .children(cells.into_iter().enumerate().map(|(col, (index, span))| {
                        let Some(item) = items.get_mut(index).and_then(Option::take) else {
                            return div().into_any_element();
                        };
                        match item {
                            DescriptionItem::Separator => div()
                                .flex_1()
                                .my(px(gap))
                                .h(px(1.))
                                .bg(theme.hair())
                                .into_any_element(),
                            DescriptionItem::Item { label, value, .. } => {
                                let label = label.draw(
                                    format!("label {index}"),
                                    Step::Label,
                                    Tone::Muted,
                                    &theme,
                                );
                                let value = value.draw(
                                    format!("value {index}"),
                                    Step::Body,
                                    Tone::Ink,
                                    &theme,
                                );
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
                                        div()
                                            .id(("term", index))
                                            .role(Role::Term)
                                            .flex_none()
                                            .px(px(pad_x))
                                            .py(px(pad_y))
                                            .when(horizontal, |name| name.w(label_width))
                                            .when(bordered && horizontal, |name| {
                                                name.fill(Fill::Panel2, &theme)
                                                    .tone(Tone::Muted, &theme)
                                                    .border_r_1()
                                                    .border_color(theme.hair())
                                            })
                                            .child(label),
                                    )
                                    .child(
                                        div()
                                            .id(("definition", index))
                                            .role(Role::Definition)
                                            .flex_1()
                                            .min_w_0()
                                            .px(px(pad_x))
                                            .py(px(pad_y))
                                            .child(value),
                                    )
                                    .into_any_element()
                            }
                        }
                    }))
            }))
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
        }
    }

    crate::test::states!(|_, _| Probe, (480., 260.), ["description-list"]);
}
