//! A file attached to a message or a form, as GPUI Kit's `attachment`: [`Attachment`], a card of its
//! [`AttachmentMedia`] (a picture or a glyph), its [`AttachmentContent`] ([`AttachmentTitle`],
//! [`AttachmentDescription`]) and its [`AttachmentActions`], in a [`AttachmentStatus`] from pending to complete;
//! [`AttachmentGroup`] lays cards in a row that scrolls across.
//!
//! A card on the panel edged with a hair, dashed while it waits and in the error's
//! line when it failed; an upload's progress is an accent bar along its foot, a busy picture is veiled under a spinner
//! or a ring, and a card that can be taken away shows its close button at its corner under the pointer.

use std::rc::Rc;

use gpui::{
    AbsoluteLength, AnyElement, App, Axis, ClickEvent, ElementId, Hsla, ImageSource,
    InteractiveElement as _, IntoElement, MouseButton, ObjectFit, ParentElement, RenderOnce,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    StyledImage as _, Window, div, img, linear_color_stop, linear_gradient,
    prelude::FluentBuilder as _, px, relative, rems,
};
use gpui_base::{InteractiveElementExt as _, StyledExt as _, is_mobile};

use crate::button::{Button, ButtonVariants as _};
use crate::component::Size;
use crate::icon::IconName;
use crate::progress_circle::ProgressCircle;
use crate::scroll::ScrollableMask;
use crate::shimmer::{ShimmerStyle, ShimmerText};
use crate::spinner::Spinner;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{Sizable, h_flex, v_flex};

/// Where an attachment is on its way.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AttachmentStatus {
    /// Waiting to be sent: its card is dashed.
    Pending,
    /// Being sent: a bar, a ring or a spinner says how far.
    Uploading,
    /// Sent, and being read on the other side: a spinner.
    Processing,
    /// It could not be sent: in the error's line, with a way to try again.
    Failed,
    /// There.
    #[default]
    Complete,
}

impl AttachmentStatus {
    /// Whether it waits to be sent.
    #[must_use]
    pub fn is_pending(self) -> bool {
        matches!(self, Self::Pending)
    }

    /// Whether it is being sent.
    #[must_use]
    pub fn is_uploading(self) -> bool {
        matches!(self, Self::Uploading)
    }

    /// Whether it is being read on the other side.
    #[must_use]
    pub fn is_processing(self) -> bool {
        matches!(self, Self::Processing)
    }

    /// Whether it could not be sent.
    #[must_use]
    pub fn is_failed(self) -> bool {
        matches!(self, Self::Failed)
    }

    /// Whether it is there.
    #[must_use]
    pub fn is_complete(self) -> bool {
        matches!(self, Self::Complete)
    }

    /// Whether it is being sent or read.
    #[must_use]
    pub fn is_in_progress(self) -> bool {
        matches!(self, Self::Uploading | Self::Processing)
    }
}

/// What a press on one of the card's controls runs.
type ControlHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A control's id and what it runs.
type Control = (ElementId, ControlHandler);

/// What the card tells its slots before they are drawn.
#[derive(Clone)]
struct SlotLayout {
    size: Size,
    status: AttachmentStatus,
    axis: Axis,
    flush: bool,
    retry: Option<Control>,
    progress: Option<f32>,
    id: Option<ElementId>,
}

/// How far the close button stands out of the card's corner.
const REMOVE_OVERHANG: f32 = 6.;

/// The hover group of a card that can be taken away.
const REMOVE_GROUP: &str = "attachment-remove";

/// The measures of a card at a size, GPUI Kit's in rems.
struct CardMetrics {
    height: AbsoluteLength,
    chip_width: AbsoluteLength,
    media: AbsoluteLength,
    padding_start: AbsoluteLength,
    padding_end: AbsoluteLength,
    card_padding: AbsoluteLength,
    gap: AbsoluteLength,
}

fn card_metrics(size: Size) -> CardMetrics {
    let r = |value: f32| AbsoluteLength::Rems(rems(value));
    let scaled = |base: gpui::Pixels, by: f32| AbsoluteLength::Pixels(base * by);
    match size {
        Size::XSmall => CardMetrics {
            height: r(2.5),
            chip_width: r(11.),
            media: r(1.75),
            padding_start: r(0.25),
            padding_end: r(0.375),
            card_padding: r(0.25),
            gap: r(0.375),
        },
        Size::Small => CardMetrics {
            height: r(3.),
            chip_width: r(12.5),
            media: r(2.),
            padding_start: r(0.375),
            padding_end: r(0.5),
            card_padding: r(0.375),
            gap: r(0.5),
        },
        Size::Large => CardMetrics {
            height: r(4.),
            chip_width: r(17.),
            media: r(2.75),
            padding_start: r(0.625),
            padding_end: r(1.),
            card_padding: r(0.75),
            gap: r(0.75),
        },
        Size::Size(value) => CardMetrics {
            height: scaled(value, 3.5),
            chip_width: scaled(value, 14.5),
            media: scaled(value, 2.375),
            padding_start: scaled(value, 0.5),
            padding_end: scaled(value, 0.75),
            card_padding: scaled(value, 0.5),
            gap: scaled(value, 0.625),
        },
        Size::Medium => CardMetrics {
            height: r(3.5),
            chip_width: r(14.5),
            media: r(2.375),
            padding_start: r(0.5),
            padding_end: r(0.75),
            card_padding: r(0.5),
            gap: r(0.625),
        },
    }
}

/// The step of a card's words: the label's for the small sizes, the body's otherwise.
fn text_step(size: Size) -> Step {
    match size {
        Size::XSmall | Size::Small => Step::Label,
        Size::Medium | Size::Large | Size::Size(_) => Step::Body,
    }
}

/// An attached file: a chip across ([`Axis::Horizontal`], the default), or a card that stands ([`Axis::Vertical`]),
/// a square picture alone when it has no content. With an id, [`Self::on_click`] opens it, [`Self::on_remove`] takes it
/// away and [`Self::on_retry`] sends it again when it failed.
#[derive(IntoElement)]
pub struct Attachment {
    id: Option<ElementId>,
    style: StyleRefinement,
    status: AttachmentStatus,
    size: Size,
    axis: Axis,
    media: Option<AttachmentMedia>,
    content: Option<AttachmentContent>,
    actions: Option<AttachmentActions>,
    on_click: Option<ControlHandler>,
    on_remove: Option<ControlHandler>,
    on_retry: Option<ControlHandler>,
    progress: Option<f32>,
    tooltip: Option<SharedString>,
}

impl Attachment {
    /// An empty, complete chip.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            status: AttachmentStatus::Complete,
            size: Size::Medium,
            axis: Axis::Horizontal,
            media: None,
            content: None,
            actions: None,
            on_click: None,
            on_remove: None,
            on_retry: None,
            progress: None,
            tooltip: None,
        }
    }

    /// Its id, which its controls and tip need.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Run `handler` when the card is pressed; it needs an [`Self::id`].
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Show a close button at its corner that runs `handler`; it needs an [`Self::id`].
    #[must_use]
    pub fn on_remove(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }

    /// Show a Retry while it failed that runs `handler`; it needs an [`Self::id`].
    #[must_use]
    pub fn on_retry(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }

    /// How much of it is sent, from 0 to 100, while it is uploading.
    #[must_use]
    pub fn progress(mut self, percent: f32) -> Self {
        self.progress = Some(percent.clamp(0., 100.));
        self
    }

    /// A tip under the pointer; it needs an [`Self::id`].
    #[must_use]
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// Where it is on its way.
    #[must_use]
    pub fn status(mut self, status: AttachmentStatus) -> Self {
        self.status = status;
        self
    }

    /// A chip across, or a card that stands.
    #[must_use]
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Its picture or glyph.
    #[must_use]
    pub fn media(mut self, media: AttachmentMedia) -> Self {
        self.media = Some(media);
        self
    }

    /// Its name and what it is.
    #[must_use]
    pub fn content(mut self, content: AttachmentContent) -> Self {
        self.content = Some(content);
        self
    }

    /// What can be done with it.
    #[must_use]
    pub fn actions(mut self, actions: AttachmentActions) -> Self {
        self.actions = Some(actions);
        self
    }

    fn layout_slots(&mut self) {
        let layout = SlotLayout {
            size: self.size,
            status: self.status,
            axis: self.axis,
            flush: self.axis == Axis::Vertical && self.content.is_none(),
            retry: self
                .status
                .is_failed()
                .then(|| self.id.clone().zip(self.on_retry.clone()))
                .flatten(),
            progress: self.progress.filter(|_| self.status.is_uploading()),
            id: self.id.clone(),
        };
        // The words carry the Retry when there are words; the picture only when there are none.
        let media_layout = SlotLayout {
            retry: layout.retry.clone().filter(|_| self.content.is_none()),
            ..layout.clone()
        };
        self.media = self.media.take().map(|media| media.layout(media_layout));
        self.content = self
            .content
            .take()
            .map(|content| content.layout(layout.clone()));
        self.actions = self
            .actions
            .take()
            .map(|actions| actions.layout_for_axis(layout.axis));
    }
}

impl Default for Attachment {
    fn default() -> Self {
        Self::new()
    }
}

impl Sizable for Attachment {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for Attachment {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Attachment {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let size = self.size;
        let axis = self.axis;
        let status = self.status;
        let has_media = self.media.is_some();
        let has_content = self.content.is_some();
        let clickable = self.id.is_some() && self.on_click.is_some();
        let remove = self.id.clone().zip(self.on_remove.take());
        let tooltip = self.id.clone().zip(self.tooltip.take());
        let progress_bar = self
            .progress
            .filter(|_| status.is_uploading() && axis == Axis::Horizontal);
        let metrics = card_metrics(size);
        let flush = axis == Axis::Vertical && !has_content;
        self.layout_slots();
        let panel = theme.panel();
        let card = div()
            .relative()
            .flex()
            .flex_row()
            .flex_none()
            .max_w_full()
            .min_w_0()
            .fill(Fill::Panel, &theme)
            .rule(
                Side::Around,
                if status.is_failed() {
                    Tone::Error
                } else {
                    Tone::Hair
                },
                &theme,
            )
            .when(status.is_pending(), gpui::Styled::border_dashed)
            .hover(move |style| {
                if clickable {
                    style.bg(theme.hover(panel))
                } else {
                    style
                }
            })
            .step(text_step(size))
            .map(|this| match axis {
                Axis::Horizontal => this
                    .items_center()
                    .h(metrics.height)
                    .gap(metrics.gap)
                    .pl(if !has_content && !has_media {
                        metrics.padding_end
                    } else {
                        metrics.padding_start
                    })
                    .pr(metrics.padding_end)
                    .when(has_content, |this| this.w(metrics.chip_width)),
                Axis::Vertical if flush => this.size(metrics.height),
                Axis::Vertical => this
                    .w(rems(7.5))
                    .flex_col()
                    .items_start()
                    .gap(metrics.gap)
                    .p(metrics.card_padding),
            })
            .when_some(self.media, ParentElement::child)
            .when_some(self.content, ParentElement::child)
            .when_some(progress_bar, |this, percent| {
                this.child(
                    div()
                        .absolute()
                        .left_0()
                        .bottom_0()
                        .h(unit(2.))
                        .w(relative(percent / 100.))
                        .bg(theme.ring()),
                )
            })
            .when_some(self.id.zip(self.on_click), |this, (id, on_click)| {
                this.child(
                    div()
                        .id(id)
                        .absolute()
                        .inset_0()
                        .on_click(move |event, window, cx| on_click(event, window, cx)),
                )
            })
            .when_some(self.actions, ParentElement::child)
            .refine_style(&self.style);
        let card = match tooltip {
            Some((id, text)) => crate::tooltip::with_tooltip(
                card.id((id.clone(), "card")),
                (id, "tip"),
                text,
                crate::Placement::Top,
                false,
                window,
                cx,
            )
            .into_any_element(),
            None => card.into_any_element(),
        };
        let Some((id, on_remove)) = remove else {
            return card;
        };
        div()
            .relative()
            .flex_none()
            .max_w_full()
            .min_w_0()
            .group(REMOVE_GROUP)
            .pt(unit(REMOVE_OVERHANG))
            .pr(unit(REMOVE_OVERHANG))
            .child(card)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .when(!is_mobile(), |this| {
                        this.opacity(0.)
                            .group_hover(REMOVE_GROUP, |this| this.opacity(1.))
                    })
                    .child(
                        Button::icon_only((id, "remove"), IconName::Close, "Remove")
                            .xsmall()
                            .on_click(move |event, window, cx| on_remove(event, window, cx)),
                    ),
            )
            .into_any_element()
    }
}

/// The button that sends a failed attachment again.
fn retry_button(id: ElementId, on_retry: ControlHandler) -> Button {
    Button::icon_only((id, "retry"), IconName::Refresh, "Retry")
        .xsmall()
        .on_click(move |event, window, cx| on_retry(event, window, cx))
}

/// An attachment's picture, from [`Self::src`], or a glyph given as a child, on a square a step off the panel. While
/// the attachment is busy a ring or a spinner stands in for the glyph, or over the picture under the veil; when it
/// failed, a warning or the retry button.
#[derive(IntoElement)]
pub struct AttachmentMedia {
    style: StyleRefinement,
    size: Option<Size>,
    status: AttachmentStatus,
    axis: Axis,
    flush: bool,
    retry: Option<Control>,
    progress: Option<f32>,
    id: Option<ElementId>,
    source: Option<ImageSource>,
    children: Vec<AnyElement>,
    overlays: Vec<AnyElement>,
}

impl AttachmentMedia {
    /// An empty slot.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            size: None,
            status: AttachmentStatus::Complete,
            axis: Axis::Horizontal,
            flush: false,
            retry: None,
            progress: None,
            id: None,
            source: None,
            children: Vec::new(),
            overlays: Vec::new(),
        }
    }

    /// The picture it shows, covering the slot.
    #[must_use]
    pub fn src(mut self, source: impl Into<ImageSource>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Something drawn over it, in the middle.
    #[must_use]
    pub fn overlay(mut self, overlay: impl IntoElement) -> Self {
        self.overlays.push(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(overlay)
                .into_any_element(),
        );
        self
    }

    fn layout(mut self, layout: SlotLayout) -> Self {
        self.size.get_or_insert(layout.size);
        self.status = layout.status;
        self.axis = layout.axis;
        self.flush = layout.flush;
        self.retry = layout.retry;
        self.progress = layout.progress;
        self.id = layout.id;
        self
    }
}

impl Default for AttachmentMedia {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for AttachmentMedia {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Sizable for AttachmentMedia {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

impl Styled for AttachmentMedia {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AttachmentMedia {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let size = self.size.unwrap_or_default();
        let metrics = card_metrics(size);
        let status = self.status;
        let has_source = self.source.is_some();
        let failed_media = status.is_failed() && !has_source;
        let id = self.id;
        let progress = self.progress;
        let busy = |tone: Tone| -> AnyElement {
            match progress {
                Some(percent) => ProgressCircle::new(match id.clone() {
                    Some(id) => ElementId::from((id, "progress")),
                    None => "attachment-progress".into(),
                })
                .value(percent)
                .accessibility_label("Uploading")
                .color(tone)
                .small()
                .into_any_element(),
                None => Spinner::new().small().color(tone).into_any_element(),
            }
        };
        let failed = |retry: Option<Control>| -> AnyElement {
            match retry {
                Some((id, on_retry)) => retry_button(id, on_retry).into_any_element(),
                None => crate::icon::Icon::new(IconName::Warn)
                    .id(match id.clone() {
                        Some(id) => ElementId::from((id, "failed")),
                        None => "attachment-failed".into(),
                    })
                    .accessibility_label("Failed")
                    .small()
                    .into_any_element(),
            }
        };
        let (glyph, veil) = if has_source {
            let veil = if status.is_in_progress() {
                Some(busy(Tone::OnPlate))
            } else if status.is_failed() {
                Some(failed(self.retry))
            } else {
                None
            };
            (None, veil)
        } else if status.is_in_progress() {
            (Some(busy(Tone::Accent)), None)
        } else if status.is_failed() {
            (Some(failed(self.retry)), None)
        } else {
            (None, None)
        };
        let image_id: ElementId = match id {
            Some(ref id) => (id.clone(), "image").into(),
            None => "attachment-image".into(),
        };
        div()
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .when(self.axis == Axis::Horizontal, |this| {
                this.size(metrics.media)
            })
            .when(self.axis == Axis::Vertical, |this| {
                this.w_full().aspect_ratio(1.)
            })
            .fill(Fill::Panel2, &theme)
            .when(failed_media, |this| {
                this.rule(Side::Around, Tone::Error, &theme)
                    .rounded(crate::draw::Radius::Key)
                    .tone(Tone::Error, &theme)
            })
            .when_some(self.source, |this, source| {
                this.child(
                    img(source)
                        .id(image_id)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                )
            })
            .map(|this| match glyph {
                Some(glyph) => this.child(glyph),
                None => this.children(self.children),
            })
            .when_some(veil, |this, control| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .fill(Fill::Veil, &theme)
                        .child(control),
                )
            })
            .children(self.overlays)
            .refine_style(&self.style)
    }
}

/// What an attachment's words hold.
enum AttachmentContentChild {
    Title(AttachmentTitle),
    Description(AttachmentDescription),
    Element(AnyElement),
}

/// An attachment's name and what it is, one under the other: while it uploads, the description says how far; when it
/// failed, a Retry follows it.
#[derive(IntoElement)]
pub struct AttachmentContent {
    style: StyleRefinement,
    vertical_layout: bool,
    status: AttachmentStatus,
    retry: Option<Control>,
    progress: Option<f32>,
    children: Vec<AttachmentContentChild>,
}

impl AttachmentContent {
    /// Empty words.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            vertical_layout: false,
            status: AttachmentStatus::Complete,
            retry: None,
            progress: None,
            children: Vec::new(),
        }
    }

    /// Put `title` after what it holds.
    #[must_use]
    pub fn title(mut self, title: AttachmentTitle) -> Self {
        self.children.push(AttachmentContentChild::Title(title));
        self
    }

    /// Put `description` after what it holds.
    #[must_use]
    pub fn description(mut self, description: AttachmentDescription) -> Self {
        self.children
            .push(AttachmentContentChild::Description(description));
        self
    }

    fn layout(mut self, layout: SlotLayout) -> Self {
        self.vertical_layout = layout.axis == Axis::Vertical;
        self.status = layout.status;
        self.retry = layout.retry;
        self.progress = layout.progress;
        for child in &mut self.children {
            match child {
                AttachmentContentChild::Title(title) => {
                    title.status.get_or_insert(layout.status);
                }
                AttachmentContentChild::Description(description) => {
                    description.status.get_or_insert(layout.status);
                }
                AttachmentContentChild::Element(_) => {}
            }
        }
        self
    }
}

impl Default for AttachmentContent {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for AttachmentContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children
            .extend(elements.into_iter().map(AttachmentContentChild::Element));
    }
}

impl Styled for AttachmentContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AttachmentContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let mut retry = self.retry.filter(|_| self.status.is_failed());
        let progress = self.progress.filter(|_| self.status.is_uploading());
        v_flex()
            .max_w_full()
            .min_w_0()
            .flex_1()
            .gap(unit(2.))
            .when(self.vertical_layout, |this| this.w_full().px(unit(4.)))
            .children(self.children.into_iter().map(|child| match child {
                AttachmentContentChild::Title(title) => title.into_any_element(),
                AttachmentContentChild::Description(mut description) => {
                    if let Some((id, on_retry)) = retry.take() {
                        h_flex()
                            .max_w_full()
                            .min_w_0()
                            .gap(unit(4.))
                            .child(description)
                            .child(div().step(Step::Label).tone(Tone::Muted, &theme).child("·"))
                            .child(
                                Button::new((id, "retry"))
                                    .label("Retry")
                                    .ghost()
                                    .xsmall()
                                    .on_click(move |event, window, cx| on_retry(event, window, cx)),
                            )
                            .into_any_element()
                    } else {
                        if let Some(percent) = progress {
                            description.text =
                                format!("{} · {}%", description.text, percent.round()).into();
                        }
                        description.into_any_element()
                    }
                }
                AttachmentContentChild::Element(element) => element,
            }))
            .refine_style(&self.style)
    }
}

/// An attachment's name, on one line, shimmering while the attachment is busy.
#[derive(IntoElement)]
pub struct AttachmentTitle {
    style: StyleRefinement,
    text: SharedString,
    status: Option<AttachmentStatus>,
    shimmer_style: Option<ShimmerStyle>,
}

impl AttachmentTitle {
    /// The name `text`.
    #[must_use]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            style: StyleRefinement::default(),
            text: text.into(),
            status: None,
            shimmer_style: None,
        }
    }

    /// Its own status, in place of the attachment's.
    #[must_use]
    pub fn status(mut self, status: AttachmentStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// How it shimmers while busy.
    #[must_use]
    pub fn with_shimmer_style(mut self, style: ShimmerStyle) -> Self {
        self.shimmer_style = Some(style);
        self
    }
}

impl Styled for AttachmentTitle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AttachmentTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let busy = self.status.is_some_and(AttachmentStatus::is_in_progress);
        div()
            .max_w_full()
            .min_w_0()
            .truncate()
            .tone(Tone::Ink, cx.theme())
            .map(|this| {
                if busy {
                    this.child(
                        ShimmerText::new(self.text)
                            .when_some(self.shimmer_style, ShimmerText::with_shimmer_style),
                    )
                } else {
                    this.child(self.text)
                }
            })
            .refine_style(&self.style)
    }
}

/// What an attachment is, on one line: muted, in the error's colour when it failed.
#[derive(IntoElement)]
pub struct AttachmentDescription {
    style: StyleRefinement,
    text: SharedString,
    status: Option<AttachmentStatus>,
}

impl AttachmentDescription {
    /// The words `text`.
    #[must_use]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            style: StyleRefinement::default(),
            text: text.into(),
            status: None,
        }
    }

    /// Its own status, in place of the attachment's.
    #[must_use]
    pub fn status(mut self, status: AttachmentStatus) -> Self {
        self.status = Some(status);
        self
    }
}

impl Styled for AttachmentDescription {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AttachmentDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let failed = self.status.is_some_and(AttachmentStatus::is_failed);
        div()
            .max_w_full()
            .min_w_0()
            .truncate()
            .step(Step::Label)
            .tone(if failed { Tone::Error } else { Tone::Muted }, cx.theme())
            .child(self.text)
            .refine_style(&self.style)
    }
}

/// What can be done with an attachment: buttons at the end of a chip, or at the top corner of a card that stands. A
/// press on them does not open the card.
#[derive(IntoElement)]
pub struct AttachmentActions {
    style: StyleRefinement,
    vertical_layout: bool,
    children: Vec<AnyElement>,
}

impl AttachmentActions {
    /// No actions yet.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            vertical_layout: false,
            children: Vec::new(),
        }
    }

    fn layout_for_axis(mut self, axis: Axis) -> Self {
        self.vertical_layout = axis == Axis::Vertical;
        self
    }
}

impl Default for AttachmentActions {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for AttachmentActions {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for AttachmentActions {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AttachmentActions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .relative()
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .gap(unit(4.))
            .when(self.vertical_layout, |this| {
                this.absolute().top(unit(12.)).right(unit(12.))
            })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(self.children)
            .refine_style(&self.style)
    }
}

/// Attachments in a row that scrolls across, the wheel's up and down turned into across; with
/// [`Self::with_edge_fade`], an end with more beyond it fades into `color`.
#[derive(IntoElement)]
pub struct AttachmentGroup {
    id: ElementId,
    style: StyleRefinement,
    scroll_handle: Option<ScrollHandle>,
    edge_fade: Option<Hsla>,
    children: Vec<AnyElement>,
}

impl AttachmentGroup {
    /// An empty row with a stable id, which keeps its scroll.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            scroll_handle: None,
            edge_fade: None,
            children: Vec::new(),
        }
    }

    /// Scroll by `handle`, which the app holds.
    #[must_use]
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Fade an end with more beyond it into `color`, the ground the row stands on.
    #[must_use]
    pub fn with_edge_fade(mut self, color: impl Into<Hsla>) -> Self {
        self.edge_fade = Some(color.into());
        self
    }
}

impl ParentElement for AttachmentGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for AttachmentGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AttachmentGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let own = window.use_keyed_state((id.clone(), "scroll"), cx, |_, _| ScrollHandle::new());
        let handle = self.scroll_handle.unwrap_or_else(|| own.read(cx).clone());
        let view_id = window.current_view();
        let fades = self.edge_fade.map(|color| {
            let max = handle.max_offset().x;
            let offset = handle.offset().x;
            let scrollable = max > px(1.);
            (
                color,
                scrollable && offset < px(-1.),
                scrollable && offset > px(1.) - max,
            )
        });
        let row = h_flex()
            .id(id)
            .w_full()
            .min_w_0()
            .gap(unit(12.))
            .py(unit(4.))
            .overflow_x_scroll()
            .lock_scroll_axis()
            .track_scroll(&handle)
            .when(fades.is_some(), |this| {
                this.on_scroll(move |_, _, cx| cx.notify(view_id))
            })
            .refine_style(&self.style)
            .children(self.children);
        let fade = |color: Hsla, leading: bool| {
            let (from, to) = if leading {
                (color, color.opacity(0.))
            } else {
                (color.opacity(0.), color)
            };
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .when(leading, gpui::Styled::left_0)
                .when(!leading, gpui::Styled::right_0)
                .w(unit(24.))
                .bg(linear_gradient(
                    90.,
                    linear_color_stop(from, 0.),
                    linear_color_stop(to, 1.),
                ))
        };
        div()
            .relative()
            .w_full()
            .min_w_0()
            .child(row)
            .child(ScrollableMask::vertical_wheel(&handle))
            .when_some(fades, |this, (color, leading, trailing)| {
                this.when(leading, |this| this.child(fade(color, true)))
                    .when(trailing, |this| this.child(fade(color, false)))
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        Axis, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
        Styled as _, Window, div, px,
    };

    use super::{
        Attachment, AttachmentActions, AttachmentContent, AttachmentDescription, AttachmentMedia,
        AttachmentStatus, AttachmentTitle,
    };
    use crate::icon::IconName;
    use crate::theme::ActiveTheme as _;
    use crate::{Sizable as _, button::Button};

    /// A chip in each status, and a card that stands.
    struct Files;

    fn chip(id: &'static str, status: AttachmentStatus, words: &'static str) -> Attachment {
        Attachment::new()
            .id(id)
            .status(status)
            .media(AttachmentMedia::new().child("PDF"))
            .content(
                AttachmentContent::new()
                    .title(AttachmentTitle::new("report.pdf"))
                    .description(AttachmentDescription::new(words)),
            )
    }

    impl Render for Files {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(8.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .bg(cx.theme().panel())
                .child(div().debug_selector(|| "complete".to_owned()).child(
                    chip("complete", AttachmentStatus::Complete, "1.2 MB").on_remove(|_, _, _| {}),
                ))
                .child(
                    div().debug_selector(|| "uploading".to_owned()).child(
                        chip("uploading", AttachmentStatus::Uploading, "1.2 MB").progress(40.),
                    ),
                )
                .child(div().debug_selector(|| "failed".to_owned()).child(
                    chip("failed", AttachmentStatus::Failed, "Not sent").on_retry(|_, _, _| {}),
                ))
                .child(
                    div()
                        .debug_selector(|| "pending".to_owned())
                        .child(chip("pending", AttachmentStatus::Pending, "Waiting").small()),
                )
                .child(
                    div().debug_selector(|| "card".to_owned()).child(
                        Attachment::new()
                            .axis(Axis::Vertical)
                            .media(AttachmentMedia::new().child("IMG"))
                            .content(
                                AttachmentContent::new().title(AttachmentTitle::new("photo.png")),
                            )
                            .actions(AttachmentActions::new().child(Button::icon_only(
                                "open",
                                IconName::ExternalLink,
                                "Open",
                            ))),
                    ),
                )
        }
    }

    crate::test::states!(
        |_: &mut Window, _: &mut Context<Files>| Files,
        (300., 460.),
        ["complete", "uploading", "failed", "pending", "card"]
    );
}
