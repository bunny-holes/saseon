//! A marker in a conversation or a log, as GPUI Kit's: [`Marker`], a muted line that says what happened between
//! messages ("Today", "Thinking…"), with a [`MarkerIcon`] and [`MarkerContent`], plain, between hair lines
//! ([`MarkerVariant::Separator`]) or over one ([`MarkerVariant::Border`]); while it is `loading`, a spinner turns before
//! it or its words shimmer.

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, StyledText, Window,
    div, prelude::FluentBuilder as _, px,
};
use gpui_base::StyledExt as _;

use crate::shimmer::{ShimmerStyle, ShimmerText};
use crate::spinner::Spinner;
use crate::styled::{RoleOverride, Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable as _, h_flex};

/// How a marker is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkerVariant {
    /// Its words alone.
    #[default]
    Plain,
    /// Its words between hair lines that fill the row; in the middle unless told.
    Separator,
    /// Its words over a hair line.
    Border,
}

/// How a loading marker shows that it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkerLoadingStyle {
    /// A spinner before its words, unless it has an icon.
    #[default]
    Spinner,
    /// Its words shimmer.
    Shimmer,
}

/// Where a marker's words stand in its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerAlignment {
    /// At the start.
    Start,
    /// In the middle.
    Center,
    /// At the end.
    End,
}

/// What a marker holds.
enum MarkerChild {
    Icon(MarkerIcon),
    Content(MarkerContent),
    Element(AnyElement),
}

/// A muted line that marks a place: its icon and words, at the label's step.
#[derive(IntoElement)]
pub struct Marker {
    id: Option<ElementId>,
    style: StyleRefinement,
    separator_style: StyleRefinement,
    variant: MarkerVariant,
    alignment: Option<MarkerAlignment>,
    loading: bool,
    loading_style: MarkerLoadingStyle,
    shimmer_style: ShimmerStyle,
    role: RoleOverride,
    children: Vec<MarkerChild>,
}

impl Marker {
    /// An empty, plain marker.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            separator_style: StyleRefinement::default(),
            variant: MarkerVariant::default(),
            alignment: None,
            loading: false,
            loading_style: MarkerLoadingStyle::default(),
            shimmer_style: ShimmerStyle::default(),
            role: RoleOverride::default(),
            children: Vec::new(),
        }
    }

    /// Its id, which a role needs.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The role a screen reader gives it (a status, a separator); it needs an [`Self::id`].
    #[must_use]
    pub fn role(mut self, role: impl Into<RoleOverride>) -> Self {
        self.role = role.into();
        self
    }

    /// How it is drawn.
    #[must_use]
    pub fn with_variant(mut self, variant: MarkerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Where its words stand: in the middle for a separator, at the start otherwise, unless told.
    #[must_use]
    pub fn alignment(mut self, alignment: MarkerAlignment) -> Self {
        self.alignment = Some(alignment);
        self
    }

    fn resolved_alignment(&self) -> MarkerAlignment {
        self.alignment.unwrap_or(match self.variant {
            MarkerVariant::Separator => MarkerAlignment::Center,
            MarkerVariant::Plain | MarkerVariant::Border => MarkerAlignment::Start,
        })
    }

    /// Whether what it marks is still going on.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// How it shows that it is loading.
    #[must_use]
    pub fn with_loading_style(mut self, loading_style: MarkerLoadingStyle) -> Self {
        self.loading_style = loading_style;
        self
    }

    /// How its words shimmer while loading.
    #[must_use]
    pub fn with_shimmer_style(mut self, shimmer_style: ShimmerStyle) -> Self {
        self.shimmer_style = shimmer_style;
        self
    }

    /// A style for a separator's lines.
    #[must_use]
    pub fn separator_style(mut self, style: StyleRefinement) -> Self {
        self.separator_style = style;
        self
    }

    /// Put `icon` after what it holds.
    #[must_use]
    pub fn icon(mut self, icon: MarkerIcon) -> Self {
        self.children.push(MarkerChild::Icon(icon));
        self
    }

    /// Put `content` after what it holds.
    #[must_use]
    pub fn content(mut self, content: MarkerContent) -> Self {
        self.children.push(MarkerChild::Content(content));
        self
    }
}

impl Default for Marker {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Marker {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children
            .extend(elements.into_iter().map(MarkerChild::Element));
    }
}

impl Styled for Marker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A hair line that fills what is left of a separator's row.
fn separator_line(style: &StyleRefinement, cx: &App) -> impl IntoElement {
    div()
        .flex_1()
        .min_w_0()
        .h(px(1.))
        .bg(cx.theme().hair())
        .refine_style(style)
}

impl RenderOnce for Marker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let variant = self.variant;
        let alignment = self.resolved_alignment();
        let loading = self.loading;
        let shimmer = loading && self.loading_style == MarkerLoadingStyle::Shimmer;
        let spinner = loading && self.loading_style == MarkerLoadingStyle::Spinner;
        let shimmer_style = self.shimmer_style;
        let has_icon = self
            .children
            .iter()
            .any(|child| matches!(child, MarkerChild::Icon(_)));
        let separator = variant == MarkerVariant::Separator;
        let children = self.children.into_iter().map(move |child| match child {
            MarkerChild::Icon(icon) => icon.into_any_element(),
            MarkerChild::Content(mut content) => {
                content.shimmer = shimmer;
                content.shimmer_style = shimmer_style;
                content.separator = separator;
                content.alignment = alignment;
                content.into_any_element()
            }
            MarkerChild::Element(element) => element,
        });
        let theme = cx.theme();
        let row = h_flex()
            .w_full()
            .min_h(unit(16.))
            .gap(unit(8.))
            .step(Step::Label)
            .tone(Tone::Muted, theme)
            .map(|this| match alignment {
                MarkerAlignment::Start => this.justify_start(),
                MarkerAlignment::Center => this.justify_center(),
                MarkerAlignment::End => this.justify_end(),
            })
            .when(variant == MarkerVariant::Border, |this| {
                this.rule(Side::Bottom, Tone::Hair, theme).pb(unit(8.))
            })
            .when(separator && alignment != MarkerAlignment::Start, |this| {
                this.child(separator_line(&self.separator_style, cx))
            })
            .when(spinner && !has_icon, |this| {
                this.child(MarkerIcon::new().child(Spinner::new().xsmall()))
            })
            .children(children)
            .when(separator && alignment != MarkerAlignment::End, |this| {
                this.child(separator_line(&self.separator_style, cx))
            })
            .refine_style(&self.style);
        match (self.id, self.role) {
            (Some(id), RoleOverride::Role(role)) => row.id(id).role(role).into_any_element(),
            (Some(id), _) => row.id(id).into_any_element(),
            (None, _) => row.into_any_element(),
        }
    }
}

/// A marker's icon, in a 16px square.
#[derive(IntoElement)]
pub struct MarkerIcon {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl MarkerIcon {
    /// An empty icon slot.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Default for MarkerIcon {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for MarkerIcon {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for MarkerIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MarkerIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        h_flex()
            .size(unit(16.))
            .flex_none()
            .items_center()
            .justify_center()
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// What a marker's words hold.
enum MarkerContentChild {
    Text(SharedString),
    Element(AnyElement),
}

/// A marker's words: they shimmer while the marker loads, unless motion is reduced.
#[derive(IntoElement)]
pub struct MarkerContent {
    style: StyleRefinement,
    shimmer: bool,
    shimmer_style: ShimmerStyle,
    separator: bool,
    alignment: MarkerAlignment,
    children: Vec<MarkerContentChild>,
}

impl MarkerContent {
    /// Empty words.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            shimmer: false,
            shimmer_style: ShimmerStyle::default(),
            separator: false,
            alignment: MarkerAlignment::Start,
            children: Vec::new(),
        }
    }

    /// Put `text` after what it holds.
    #[must_use]
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.children.push(MarkerContentChild::Text(text.into()));
        self
    }
}

impl Default for MarkerContent {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for MarkerContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children
            .extend(elements.into_iter().map(MarkerContentChild::Element));
    }
}

impl Styled for MarkerContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MarkerContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let animate = self.shimmer && !cx.reduce_motion();
        let shimmer_style = self.shimmer_style;
        let children = self
            .children
            .into_iter()
            .enumerate()
            .map(move |(ix, child)| match child {
                MarkerContentChild::Text(text) if animate => ShimmerText::new(text)
                    .id(("marker-loading-text", ix))
                    .with_shimmer_style(shimmer_style)
                    .into_any_element(),
                MarkerContentChild::Text(text) => StyledText::new(text).into_any_element(),
                MarkerContentChild::Element(element) => element,
            });
        div()
            .min_w_0()
            .when(self.separator, gpui::Styled::flex_none)
            .map(|this| match self.alignment {
                MarkerAlignment::Start => this.text_left(),
                MarkerAlignment::Center => this.text_center(),
                MarkerAlignment::End => this.text_right(),
            })
            .refine_style(&self.style)
            .children(children)
    }
}
