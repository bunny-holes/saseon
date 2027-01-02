//! A form: fields, each a control under its name, in columns, with a row of buttons at the end.
//!
//! ```
//! use saseon::ParentElement as _;
//! use saseon::form::{field, v_form};
//!
//! let form = v_form()
//!     .child(field().label("Name").required(true).child("…"))
//!     .child(field().label("About").description("A line or two."));
//! # let _ = form;
//! ```

use gpui::{
    AlignItems, AnyElement, App, Axis, Div, ElementId, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::{LogicalStyledExt as _, StyledExt as _};

use crate::a11y::static_text;
use crate::live_region::LiveRegion;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

/// A form whose fields stand under one another, each name over its control.
#[must_use]
pub fn v_form() -> Form {
    Form::vertical()
}

/// A form whose fields stand under one another, each name beside its control.
#[must_use]
pub fn h_form() -> Form {
    Form::horizontal()
}

/// A field without a name.
#[must_use]
pub fn field() -> Field {
    Field::new()
}

/// What a [`Form`] hands each of its fields.
#[derive(Clone, Copy)]
struct FieldProps {
    size: Size,
    layout: Axis,
    label_width: Pixels,
    label_size: Option<gpui::AbsoluteLength>,
}

impl Default for FieldProps {
    fn default() -> Self {
        Self {
            size: Size::default(),
            layout: Axis::Vertical,
            label_width: px(140.),
            label_size: None,
        }
    }
}

/// Fields in a grid of [`Self::columns`], GPUI Kit's `Form`: each field's name over its control ([`Self::vertical`])
/// or beside it in a column of [`Self::label_width`] ([`Self::horizontal`]), and a [`Self::footer`] at the end, its
/// buttons at the end of the row. Its size ([`Sizable`]) sets the room between the fields.
#[derive(IntoElement)]
pub struct Form {
    id: ElementId,
    style: StyleRefinement,
    props: FieldProps,
    columns: usize,
    fields: Vec<Field>,
    footer: Option<AnyElement>,
}

impl Form {
    /// An empty form of one column, each name over its control.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: "form".into(),
            style: StyleRefinement::default(),
            props: FieldProps::default(),
            columns: 1,
            fields: Vec::new(),
            footer: None,
        }
    }

    /// Who it is, for two forms side by side, whose fields are told apart by it; "form" unless told.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Each name beside its control.
    #[must_use]
    pub fn horizontal() -> Self {
        Self::new().layout(Axis::Horizontal)
    }

    /// Each name over its control.
    #[must_use]
    pub fn vertical() -> Self {
        Self::new().layout(Axis::Vertical)
    }

    /// How a name stands to its control: over it, or beside it.
    #[must_use]
    pub fn layout(mut self, layout: Axis) -> Self {
        self.props.layout = layout;
        self
    }

    /// The width of the names' column beside the controls; 140 pixels unless told.
    #[must_use]
    pub fn label_width(mut self, width: Pixels) -> Self {
        self.props.label_width = width;
        self
    }

    /// The text size of field labels. A size in rems follows the user's text scale.
    #[must_use]
    pub fn label_text_size(mut self, size: impl Into<gpui::AbsoluteLength>) -> Self {
        self.props.label_size = Some(size.into());
        self
    }

    /// Put `field` after the ones it has.
    #[must_use]
    pub fn child(mut self, field: impl Into<Field>) -> Self {
        self.fields.push(field.into());
        self
    }

    /// Put `fields` after the ones it has.
    #[must_use]
    pub fn children(mut self, fields: impl IntoIterator<Item = Field>) -> Self {
        self.fields.extend(fields);
        self
    }

    /// A row at the end, across every column, its content at the end: the form's buttons.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// How many columns the fields stand in; one unless told.
    #[must_use]
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }
}

impl Default for Form {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Form {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The room between its fields, handed on to them.
impl Sizable for Form {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.props.size = size.into();
        self
    }
}

impl RenderOnce for Form {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let props = self.props;
        let gap = match props.size {
            Size::XSmall | Size::Small => 6.,
            Size::Large => 12.,
            Size::Medium | Size::Size(_) => 8.,
        };
        let columns = u16::try_from(self.columns).unwrap_or(u16::MAX);
        div()
            .id(self.id)
            .w_full()
            .grid()
            .grid_cols(columns)
            .gap_x(unit(gap * 3.))
            .gap_y(unit(gap))
            .children(
                self.fields
                    .into_iter()
                    .enumerate()
                    .filter(|(_, field)| field.visible)
                    .map(|(ix, mut field)| {
                        field.ix = ix;
                        field.props = props;
                        field
                    }),
            )
            .when_some(self.footer, |form, footer| {
                form.child(
                    div()
                        .flex_row_dir(cx)
                        .col_span_full()
                        .min_w_0()
                        .justify_end()
                        .gap_by(Space::Near)
                        .child(footer),
                )
            })
            .refine_style(&self.style)
    }
}

type Draw = std::rc::Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// A field's name or description: words, or what the app draws in their place.
#[derive(Clone)]
enum Words {
    Text(SharedString),
    Drawn(Draw),
}

impl Words {
    fn text(&self) -> Option<SharedString> {
        match self {
            Self::Text(text) => Some(text.clone()),
            Self::Drawn(_) => None,
        }
    }

    fn draw(self, window: &mut Window, cx: &mut App) -> AnyElement {
        match self {
            Self::Text(text) => text.into_any_element(),
            Self::Drawn(draw) => draw(window, cx),
        }
    }
}

/// A field of a [`Form`], GPUI Kit's `Field`: its control (its children) with its name, a star when it is required, and
/// under it a muted line about it, or the error in its place. A screen reader reads it as a group named by its name, with
/// the line in it, and is told of an error as it appears.
#[derive(IntoElement)]
pub struct Field {
    ix: usize,
    props: FieldProps,
    style: StyleRefinement,
    label: Option<Words>,
    label_indent: bool,
    description: Option<Words>,
    error: Option<SharedString>,
    children: Vec<AnyElement>,
    visible: bool,
    required: bool,
    align_items: Option<AlignItems>,
    col_span: u16,
}

impl Field {
    /// A field without a name, its control at the top of its row.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ix: 0,
            props: FieldProps::default(),
            style: StyleRefinement::default(),
            label: None,
            label_indent: true,
            description: None,
            error: None,
            children: Vec::new(),
            visible: true,
            required: false,
            align_items: None,
            col_span: 1,
        }
    }

    /// Its name.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(Words::Text(label.into()));
        self
    }

    /// Names the field with what `label` draws, as GPUI Kit's. Assistive technology reads the group without a name;
    /// give it words with [`Self::label`] where they can be.
    #[must_use]
    pub fn label_fn<F, E>(mut self, label: F) -> Self
    where
        E: IntoElement,
        F: Fn(&mut Window, &mut App) -> E + 'static,
    {
        self.label = Some(Words::Drawn(std::rc::Rc::new(move |window, cx| {
            label(window, cx).into_any_element()
        })));
        self
    }

    /// Whether a field without a name keeps the names' column beside its control, to line up with the others; it does
    /// unless told.
    #[must_use]
    pub fn label_indent(mut self, indent: bool) -> Self {
        self.label_indent = indent;
        self
    }

    /// A muted line under the control about what to give.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(Words::Text(description.into()));
        self
    }

    /// Says more of the field with what `description` draws, in the muted tone, as GPUI Kit's.
    #[must_use]
    pub fn description_fn<F, E>(mut self, description: F) -> Self
    where
        E: IntoElement,
        F: Fn(&mut Window, &mut App) -> E + 'static,
    {
        self.description = Some(Words::Drawn(std::rc::Rc::new(move |window, cx| {
            description(window, cx).into_any_element()
        })));
        self
    }

    /// What is wrong with what was given, in the error tone in place of the description.
    #[must_use]
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Whether it is drawn at all; it is unless told.
    #[must_use]
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Whether it must be given, marked by a star after its name.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Its name and control at the top of their row.
    #[must_use]
    pub fn items_start(mut self) -> Self {
        self.align_items = Some(AlignItems::Start);
        self
    }

    /// Its name and control at the bottom of their row.
    #[must_use]
    pub fn items_end(mut self) -> Self {
        self.align_items = Some(AlignItems::End);
        self
    }

    /// Its name and control in the middle of their row.
    #[must_use]
    pub fn items_center(mut self) -> Self {
        self.align_items = Some(AlignItems::Center);
        self
    }

    /// How many of the form's columns it spans.
    #[must_use]
    pub fn col_span(mut self, col_span: u16) -> Self {
        self.col_span = col_span.max(1);
        self
    }
}

impl Default for Field {
    fn default() -> Self {
        Self::new()
    }
}

/// Its control.
impl ParentElement for Field {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Field {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let quiet = theme.is_quiet();
        let layout = self.props.layout;
        let beside = layout == Axis::Horizontal;
        let label_width = beside.then_some(self.props.label_width);
        let has_label = self.label.is_some() || self.label_indent;
        let gap = if self.props.size == Size::Large {
            8.
        } else {
            4.
        };
        let row = |cx: &App| -> Div {
            if beside {
                div().flex_row_dir(cx)
            } else {
                div().flex().flex_col()
            }
        };
        let label_column =
            move || div().when_some(label_width, |column, width| column.w(width).flex_shrink_0());
        let name = self.label.as_ref().and_then(Words::text);
        let label = self.label.map(|label| label.draw(window, cx));
        let below = match (self.error, self.description) {
            (Some(error), _) => Some(
                LiveRegion::new("field-error", error)
                    .min_w_0()
                    .step(Step::Small)
                    .tone(Tone::Error, &theme)
                    .into_any_element(),
            ),
            (None, Some(description)) => {
                let words = description.text();
                let line = div()
                    .min_w_0()
                    .step(Step::Small)
                    .tone(Tone::Muted, &theme)
                    .child(description.draw(window, cx));
                Some(match words {
                    Some(words) => static_text("field-description", words, line).into_any_element(),
                    None => line.into_any_element(),
                })
            }
            (None, None) => None,
        };
        div()
            .id(("field", self.ix))
            .role(Role::Group)
            .when_some(name, gpui::StatefulInteractiveElement::aria_label)
            .flex()
            .flex_col()
            .flex_1()
            .gap(unit(gap / 2.))
            .col_span(self.col_span)
            .refine_style(&self.style)
            .child(
                row(cx)
                    .gap(unit(if beside { gap } else { gap / 2. }))
                    .when_some(self.align_items, |row, align| match align {
                        AlignItems::End => row.items_end(),
                        AlignItems::Center => row.items_center(),
                        _ => row.items_start(),
                    })
                    .when(has_label, |row| {
                        row.child(label_column().when_some(label, |column, label| {
                            column.child(
                                div()
                                    .flex_row_dir(cx)
                                    .gap_by(Space::Tight)
                                    .step(Step::Label)
                                    .when_some(self.props.label_size, Styled::text_size)
                                    // Among quiet edges the value leads, not its name.
                                    .tone(if quiet { Tone::Muted } else { Tone::Ink }, &theme)
                                    .when(quiet, |name| name.font_weight(gpui::FontWeight::NORMAL))
                                    .child(div().overflow_x_hidden().child(label))
                                    .when(self.required, |name| {
                                        name.child(div().tone(Tone::Error, &theme).child("*"))
                                    }),
                            )
                        }))
                    })
                    .child(div().w_full().flex_1().min_w_0().children(self.children)),
            )
            .when_some(below, |field, below| {
                field.child(
                    row(cx)
                        .gap(unit(if beside { gap } else { gap / 2. }))
                        .when(has_label && beside, |row| row.child(label_column()))
                        .child(below),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Entity, Render};

    use super::*;
    use crate::input::{Input, InputState};

    struct Probe {
        name: Entity<InputState>,
        mail: Entity<InputState>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                name: cx.new(|cx| InputState::new(window, cx).placeholder("Ann Lee")),
                mail: cx.new(|cx| InputState::new(window, cx).default_value("ann@")),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(8.))
                .bg(cx.theme().panel())
                .flex()
                .flex_col()
                .gap(px(24.))
                .child(
                    div().debug_selector(|| "vertical".into()).child(
                        v_form()
                            .id("account")
                            .child(
                                field()
                                    .label("Name")
                                    .required(true)
                                    .child(Input::new(&self.name).accessibility_label("Name")),
                            )
                            .child(
                                field()
                                    .label("Mail")
                                    .error("A mail address has a domain after the @.")
                                    .child(Input::new(&self.mail).accessibility_label("Mail")),
                            ),
                    ),
                )
                .child(
                    div().debug_selector(|| "horizontal".into()).child(
                        h_form()
                            .id("profile")
                            .label_width(px(80.))
                            .child(
                                field()
                                    .label("About")
                                    .description("A line or two.")
                                    .child("Nothing yet"),
                            )
                            .child(field().child("No name, in line")),
                    ),
                )
        }
    }

    crate::test::states!(Probe::new, (360., 300.), ["vertical", "horizontal"]);
}

#[cfg(test)]
mod kit_shape {
    use gpui::{Context, Render};

    use super::*;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p(px(8.)).bg(cx.theme().panel()).child(
                div().debug_selector(|| "drawn".into()).child(
                    v_form().id("drawn").child(
                        field()
                            .label_fn(|_, _| div().child("Drawn name"))
                            .description_fn(|_, _| div().child("A drawn line under it."))
                            .child("Its control"),
                    ),
                ),
            )
        }
    }

    crate::test::states!(|_, _| Probe, (300., 120.), ["drawn"]);
}
