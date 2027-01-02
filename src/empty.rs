//! What a place shows while it holds nothing: what would be here, and what to do about it.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _,
};

use crate::a11y::static_text;
use crate::draw::{Hole, field_round};
use crate::space::Space;
use crate::styled::StyledExt as _;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Tone};

/// Half a step of the field, in pixels.
const FIELD: f32 = 6.;

/// GPUI Kit's `Empty` in saseon's lines: a box edged with a dashed hair line on a field of dots, where nothing stands, its
/// parts in a column in its middle, which the dots leave clear: the [`EmptyHeader`] (a picture, a title and a line under it), then the [`EmptyContent`] (what to do, such as a button),
/// then any other children.
///
/// ```
/// use saseon::{IntoElement, ParentElement as _};
/// use saseon::button::Button;
/// use saseon::empty::{Empty, EmptyContent, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle};
/// use saseon::icon::{Icon, IconName};
///
/// # fn view() -> impl IntoElement {
/// Empty::new()
///     .header(
///         EmptyHeader::new()
///             .media(
///                 EmptyMedia::new()
///                     .with_variant(EmptyMediaVariant::Icon)
///                     .child(Icon::new(IconName::Inbox).id("inbox").accessibility_label("Inbox")),
///             )
///             .title(EmptyTitle::new().accessibility_label("No messages").child("No messages")),
///     )
///     .content(EmptyContent::new().child(Button::new("write").label("Write one")))
/// # }
/// ```
#[derive(IntoElement, Default)]
pub struct Empty {
    header: Option<EmptyHeader>,
    content: Option<EmptyContent>,
    children: Vec<AnyElement>,
    style: gpui::StyleRefinement,
}

impl Empty {
    /// An empty place with nothing said yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// What would be here: its picture, title and line.
    #[must_use]
    pub fn header(mut self, header: EmptyHeader) -> Self {
        self.header = Some(header);
        self
    }

    /// What to do about it, under the header.
    #[must_use]
    pub fn content(mut self, content: EmptyContent) -> Self {
        self.content = Some(content);
        self
    }
}

impl ParentElement for Empty {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for Empty {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Empty {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let hole = Hole::default();
        let stands = Rc::clone(&hole);
        div()
            .debug_selector(|| "empty".to_owned())
            .relative()
            .on_children_prepainted(move |children, _, _| {
                // The first is the field itself.
                let round = children.into_iter().skip(1);
                stands.set(round.reduce(|one, other| one.union(&other)));
            })
            .child(field_round(FIELD, theme.field(), hole))
            .flex()
            .flex_col()
            .flex_1()
            .w_full()
            .min_w_0()
            .items_center()
            .justify_center()
            .gap_by(Space::Inset)
            .pad(Space::Section)
            .rounded(crate::draw::Radius::Row)
            .border_1()
            .border_dashed()
            .border_color(theme.hair())
            .text_center()
            .tone(Tone::Ink, &theme)
            .refine_style(&self.style)
            .children(self.header)
            .children(self.content)
            .children(self.children)
    }
}

/// The picture, the title and the line of an [`Empty`], in that order, each when given.
#[derive(IntoElement, Default)]
pub struct EmptyHeader {
    media: Option<EmptyMedia>,
    title: Option<EmptyTitle>,
    description: Option<EmptyDescription>,
    style: gpui::StyleRefinement,
}

impl EmptyHeader {
    /// A header with nothing in it yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The picture over the title.
    #[must_use]
    pub fn media(mut self, media: EmptyMedia) -> Self {
        self.media = Some(media);
        self
    }

    /// The title.
    #[must_use]
    pub fn title(mut self, title: EmptyTitle) -> Self {
        self.title = Some(title);
        self
    }

    /// The line under the title.
    #[must_use]
    pub fn description(mut self, description: EmptyDescription) -> Self {
        self.description = Some(description);
        self
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for EmptyHeader {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for EmptyHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .max_w(unit(360.))
            .gap_by(Space::Tight)
            .refine_style(&self.style)
            .children(self.media)
            .children(self.title)
            .children(self.description)
    }
}

/// How an [`EmptyMedia`] holds its picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyMediaVariant {
    /// As it is: an image, an avatar, anything drawn.
    #[default]
    Default,
    /// An icon in a 40px square filled with `panel2` and edged with the hair.
    Icon,
}

/// The picture of an [`Empty`]: an icon, an image, an avatar.
#[derive(IntoElement, Default)]
pub struct EmptyMedia {
    variant: EmptyMediaVariant,
    children: Vec<AnyElement>,
}

impl EmptyMedia {
    /// A picture held as it is.
    pub fn new() -> Self {
        Self::default()
    }

    /// How it holds its picture.
    #[must_use]
    pub fn with_variant(mut self, variant: EmptyMediaVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl ParentElement for EmptyMedia {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for EmptyMedia {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        div()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .justify_center()
            .mb(unit(8.))
            .when(self.variant == EmptyMediaVariant::Icon, |media| {
                media
                    .size(unit(40.))
                    .fill(Fill::Panel2, &theme)
                    .rounded(crate::draw::Radius::Row)
                    .border_1()
                    .border_color(theme.hair())
                    .tone(Tone::Muted, &theme)
            })
            .children(self.children)
    }
}

macro_rules! words {
    ($(#[$meta:meta])* $name:ident, $what:literal, $step:expr, $tone:expr) => {
        $(#[$meta])*
        #[derive(IntoElement, Default)]
        pub struct $name {
            name: SharedString,
            children: Vec<AnyElement>,
        }

        impl $name {
            #[doc = concat!("The ", $what, ", with no words yet.")]
            pub fn new() -> Self {
                Self::default()
            }

            /// What assistive technology reads: the words it shows, since GPUI puts no text of a box in the
            /// accessibility tree.
            #[must_use]
            pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
                self.name = name.into();
                self
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                let theme = *cx.theme();
                let words = div()
                    .max_w_full()
                    .min_w_0()
                    .step($step)
                    .tone($tone, &theme)
                    .children(self.children);
                static_text(
                    ElementId::Name(format!(concat!($what, ": {}"), self.name).into()),
                    self.name,
                    words,
                )
            }
        }
    };
}

words!(
    /// The title of an [`Empty`]: what is missing, in the strong step and the ink.
    EmptyTitle,
    "title",
    Step::Strong,
    Tone::Ink
);

words!(
    /// The line under an [`Empty`]'s title, muted: why it is empty, or what would fill it.
    EmptyDescription,
    "description",
    Step::Body,
    Tone::Muted
);

/// What to do about an [`Empty`]: its commands in a row, under the header.
#[derive(IntoElement, Default)]
pub struct EmptyContent {
    children: Vec<AnyElement>,
    style: gpui::StyleRefinement,
}

impl EmptyContent {
    /// A row with nothing in it yet.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for EmptyContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for EmptyContent {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for EmptyContent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_wrap()
            .justify_center()
            .gap_by(Space::Near)
            .refine_style(&self.style)
            .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;
    use crate::button::Button;
    use crate::icon::{Icon, IconName};
    use gpui::px;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .p(px(8.))
                .size_full()
                .bg(cx.theme().panel())
                .child(
                    Empty::new()
                        .header(
                            EmptyHeader::new()
                                .media(
                                    EmptyMedia::new()
                                        .with_variant(EmptyMediaVariant::Icon)
                                        .child(
                                            Icon::new(IconName::Inbox)
                                                .id("inbox")
                                                .accessibility_label("Inbox"),
                                        ),
                                )
                                .title(
                                    EmptyTitle::new()
                                        .accessibility_label("No messages")
                                        .child("No messages"),
                                )
                                .description(
                                    EmptyDescription::new()
                                        .accessibility_label("What comes in shows here.")
                                        .child("What comes in shows here."),
                                ),
                        )
                        .content(
                            EmptyContent::new().child(Button::new("write").label("Write one")),
                        ),
                )
        }
    }

    crate::test::states!(|_, _| Probe, (360., 240.), ["empty", "write"]);
}
