//! Content and conversation samples compiled against both libraries.
use std::sync::Arc;

use super::{Comparison, Grid};
use crate::ui::{
    AppContext as _, AssetSource as _, Axis, Context, Div, Entity, FontWeight, Hsla, Image,
    ImageFormat, IntoElement, Keystroke, ObjectFit, ParentElement as _, SharedString,
    StyleRefinement, Styled as _, StyledImage as _, Subscription, Window,
    assets::{AllAssets, IconName as Symbol},
    base,
    component::{
        Disableable as _, Icon, Selectable as _, Sizable as _, Size,
        attachment::{
            Attachment, AttachmentActions, AttachmentContent, AttachmentDescription,
            AttachmentGroup, AttachmentMedia, AttachmentStatus, AttachmentTitle,
        },
        avatar::Avatar,
        bubble::{Bubble, BubbleGroup, BubbleReactionSide, BubbleReactions, BubbleVariant},
        button::{Button, ButtonVariants as _},
        input::{Input, InputEvent, InputState},
        kbd::Kbd,
        label::{HighlightsMatch, Label},
        live_region::LiveRegion,
        marker::{
            Marker, MarkerAlignment, MarkerContent, MarkerIcon, MarkerLoadingStyle, MarkerVariant,
        },
        message::{
            Message, MessageAlignment, MessageAvatar, MessageContent, MessageFooter, MessageGroup,
            MessageHeader,
        },
        message_scroller::{MessageScroller, MessageScrollerState},
        spinner::Spinner,
        text::{TaskToggleEvent, TextView},
    },
    div, img,
    prelude::FluentBuilder as _,
    px, radians,
};

#[derive(Default)]
pub(super) struct State {
    attachment: AttachmentState,
    message: MessageState,
    scroller: ScrollerState,
    live_region: LiveRegionState,
    label: LabelState,
    text_view: TextViewDemoState,
    kbd: KbdState,
    icon: IconState,
    bubble: BubbleState,
    image: ImageState,
    marker: MarkerState,
}

pub(super) fn render(
    slug: &str,
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    match slug {
        "attachment" => render_attachment(view, cx, grid),
        "message" => render_message(view, cx, grid),
        "message-scroller" => render_message_scroller(view, cx, grid),
        "live-region" => render_live_region(view, cx, grid),
        "label" => render_label(view, window, cx, grid),
        "text-view" => render_text_view(view, cx, grid),
        "kbd" => render_kbd(view, cx, grid),
        "icon" => render_icon(view, cx, grid),
        "bubble" => render_bubble(view, cx, grid),
        "image" => render_image(view, cx, grid),
        "marker" => render_marker(view, cx, grid),
        _ => unreachable!("unknown content slug: {slug}"),
    }
}

fn theme_colors(cx: &Context<Comparison>) -> base::ColorTokens {
    base::Theme::global(cx).tokens.colors
}

fn color_hex(color: Hsla) -> String {
    let rgb = color.to_rgb();
    let byte = |channel: f32| (channel.clamp(0., 1.) * 255.).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(rgb.r), byte(rgb.g), byte(rgb.b))
}

fn asset_svg_bytes(icon: Symbol, color: Hsla) -> Vec<u8> {
    let path = icon.path();
    let raw = AllAssets
        .load(path.as_ref())
        .ok()
        .flatten()
        .map(|bytes| bytes.into_owned())
        .unwrap_or_default();
    tint_svg(&raw, &color_hex(color))
}

fn tint_svg(raw: &[u8], hex: &str) -> Vec<u8> {
    match std::str::from_utf8(raw) {
        Ok(text) => text
            .replace("currentColor", hex)
            .replace("stroke=\"#000\"", &format!("stroke=\"{hex}\""))
            .replace("stroke=\"#000000\"", &format!("stroke=\"{hex}\""))
            .into_bytes(),
        Err(_) => raw.to_vec(),
    }
}

fn asset_image(icon: Symbol, color: Hsla) -> Arc<Image> {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        asset_svg_bytes(icon, color),
    ))
}

fn named_icon(icon: Icon, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Icon {
    let id = id.into();
    let label = label.into();
    let _ = (&id, &label);
    library!(icon.id(id).accessibility_label(label), icon)
}

fn control_bar() -> Div {
    div().flex().flex_wrap().items_center().gap(px(8.))
}

fn full_panel(cx: &Context<Comparison>) -> Div {
    let colors = theme_colors(cx);
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(12.))
        .border_1()
        .border_color(colors.border)
}

// ---------------------------------------------------------------------------
// 1. Attachment
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct AttachmentEntry {
    id: usize,
    name: SharedString,
    detail: SharedString,
    status: AttachmentStatus,
    progress: f32,
    vertical: bool,
    symbol: Symbol,
}

struct AttachmentState {
    items: Vec<AttachmentEntry>,
    next_id: usize,
    upload_progress: f32,
    failed_retried: bool,
    retries: usize,
    last: String,
}

impl AttachmentState {
    fn initial_items() -> Vec<AttachmentEntry> {
        vec![
            AttachmentEntry {
                id: 1,
                name: "diagram.svg".into(),
                detail: "SVG · 24 KB".into(),
                status: AttachmentStatus::Complete,
                progress: 100.,
                vertical: true,
                symbol: Symbol::Image,
            },
            AttachmentEntry {
                id: 2,
                name: "notes.pdf".into(),
                detail: "Uploading".into(),
                status: AttachmentStatus::Uploading,
                progress: 60.,
                vertical: false,
                symbol: Symbol::FileText,
            },
            AttachmentEntry {
                id: 3,
                name: "archive.zip".into(),
                detail: "Upload failed".into(),
                status: AttachmentStatus::Failed,
                progress: 0.,
                vertical: false,
                symbol: Symbol::Paperclip,
            },
            AttachmentEntry {
                id: 4,
                name: "draft.md".into(),
                detail: "Queued".into(),
                status: AttachmentStatus::Pending,
                progress: 0.,
                vertical: false,
                symbol: Symbol::FileText,
            },
        ]
    }
}

impl Default for AttachmentState {
    fn default() -> Self {
        Self {
            items: Self::initial_items(),
            next_id: 5,
            upload_progress: 65.,
            failed_retried: false,
            retries: 0,
            last: "Ready".to_owned(),
        }
    }
}

fn render_attachment(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let colors = theme_colors(cx);
    let state = &view.content.attachment;

    let toolbar = control_bar()
        .child(
            Button::new("att-add")
                .outline()
                .small()
                .icon(Symbol::Plus)
                .label("Add")
                .on_click(cx.listener(|view, _, _, cx| {
                    let s = &mut view.content.attachment;
                    let id = s.next_id;
                    s.next_id += 1;
                    let name: SharedString = format!("clip-{id}.svg").into();
                    s.items.push(AttachmentEntry {
                        id,
                        name: name.clone(),
                        detail: "SVG · Ready".into(),
                        status: AttachmentStatus::Complete,
                        progress: 100.,
                        vertical: id.is_multiple_of(2),
                        symbol: Symbol::Image,
                    });
                    s.last = format!("Added {name}");
                    cx.notify();
                })),
        )
        .child(
            Button::new("att-step")
                .outline()
                .small()
                .label("+20% upload")
                .on_click(cx.listener(|view, _, _, cx| {
                    let s = &mut view.content.attachment;
                    s.upload_progress = if s.upload_progress >= 100. {
                        20.
                    } else {
                        (s.upload_progress + 20.).min(100.)
                    };
                    for item in &mut s.items {
                        if item.status == AttachmentStatus::Uploading {
                            item.progress = (item.progress + 20.).min(100.);
                            if item.progress >= 100. {
                                item.status = AttachmentStatus::Complete;
                                item.detail = "Uploaded".into();
                            }
                        }
                    }
                    s.last = format!("Progress {}%", s.upload_progress as u32);
                    cx.notify();
                })),
        )
        .child(
            Button::new("att-reset")
                .ghost()
                .small()
                .label("Reset")
                .on_click(cx.listener(|view, _, _, cx| {
                    let s = &mut view.content.attachment;
                    s.items = AttachmentState::initial_items();
                    s.upload_progress = 65.;
                    s.failed_retried = false;
                    s.last = "Reset composer".to_owned();
                    cx.notify();
                })),
        );

    let cards = state.items.iter().map(|entry| {
        let entry_id = entry.id;
        let name = entry.name.clone();
        let click_name = entry.name.clone();
        let retry_name = entry.name.clone();
        let media = if entry.vertical {
            AttachmentMedia::new().src(asset_image(entry.symbol, colors.primary))
        } else {
            AttachmentMedia::new().child(Icon::new(entry.symbol))
        };
        let mut card = Attachment::new()
            .id(("att-item", entry_id))
            .status(entry.status)
            .media(media)
            .content(
                AttachmentContent::new()
                    .title(AttachmentTitle::new(entry.name.clone()))
                    .description(AttachmentDescription::new(entry.detail.clone())),
            )
            .on_click(cx.listener(move |view, _, _, cx| {
                view.content.attachment.last = format!("Selected {click_name}");
                cx.notify();
            }))
            .on_remove(cx.listener(move |view, _, _, cx| {
                let s = &mut view.content.attachment;
                s.items.retain(|item| item.id != entry_id);
                s.last = format!("Removed {name}");
                cx.notify();
            }));
        if entry.vertical {
            card = card.axis(Axis::Vertical);
        }
        if entry.status == AttachmentStatus::Uploading {
            card = card.progress(entry.progress);
        }
        if entry.status == AttachmentStatus::Failed {
            card = card
                .tooltip("Upload failed · Click to retry")
                .on_retry(cx.listener(move |view, _, _, cx| {
                    let s = &mut view.content.attachment;
                    if let Some(item) = s.items.iter_mut().find(|item| item.id == entry_id) {
                        item.status = AttachmentStatus::Uploading;
                        item.progress = 40.;
                        item.detail = "Retrying".into();
                    }
                    s.retries += 1;
                    s.last = format!("Retrying {retry_name}");
                    cx.notify();
                }));
        }
        card
    });

    let composer = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .py(px(10.))
        .child(toolbar)
        .child(if state.items.is_empty() {
            div()
                .text_size(px(12.))
                .text_color(colors.muted_foreground)
                .child("No attachments left. Press Add or Reset.")
                .into_any_element()
        } else {
            AttachmentGroup::new("att-composer-group")
                .with_edge_fade(colors.background)
                .children(cards)
                .into_any_element()
        });

    let status_chip =
        |id: &'static str, title: &'static str, detail: &'static str, status: AttachmentStatus| {
            Attachment::new()
                .id(id)
                .status(status)
                .media(AttachmentMedia::new().child(Icon::new(Symbol::FileText)))
                .content(
                    AttachmentContent::new()
                        .title(AttachmentTitle::new(title))
                        .description(AttachmentDescription::new(detail)),
                )
        };

    let failed_card = if state.failed_retried {
        Attachment::new()
            .id("att-status-failed")
            .status(AttachmentStatus::Complete)
            .media(AttachmentMedia::new().child(Icon::new(Symbol::CircleCheck)))
            .content(
                AttachmentContent::new()
                    .title(AttachmentTitle::new("report.zip"))
                    .description(AttachmentDescription::new("Retried · Complete")),
            )
            .on_click(cx.listener(|view, _, _, cx| {
                view.content.attachment.failed_retried = false;
                view.content.attachment.last = "Reset failed sample".to_owned();
                cx.notify();
            }))
    } else {
        status_chip(
            "att-status-failed",
            "report.zip",
            "Network error",
            AttachmentStatus::Failed,
        )
        .tooltip("Retry failed upload")
        .on_retry(cx.listener(|view, _, _, cx| {
            let s = &mut view.content.attachment;
            s.failed_retried = true;
            s.retries += 1;
            s.last = "Retried report.zip".to_owned();
            cx.notify();
        }))
    };

    let preview_card = Attachment::new()
        .id("att-preview-card")
        .axis(Axis::Vertical)
        .media(AttachmentMedia::new().src(asset_image(Symbol::Compass, colors.foreground)))
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new("compass.svg"))
                .description(AttachmentDescription::new("Vector · Built-in")),
        )
        .on_click(cx.listener(|view, _, _, cx| {
            view.content.attachment.last = "Opened preview card".to_owned();
            cx.notify();
        }))
        .actions(
            AttachmentActions::new().child(
                Button::new("att-preview-open")
                    .ghost()
                    .xsmall()
                    .label("Open")
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.content.attachment.last = "Clicked Open action".to_owned();
                        cx.notify();
                    })),
            ),
        );

    let sizes = [
        ("XSmall", Size::XSmall),
        ("Small", Size::Small),
        ("Medium", Size::Medium),
        ("Large", Size::Large),
    ]
    .into_iter()
    .map(|(label, size)| {
        let name = label;
        grid.row(
            label,
            status_chip(
                match size {
                    Size::XSmall => "att-size-xs",
                    Size::Small => "att-size-sm",
                    Size::Medium => "att-size-md",
                    _ => "att-size-lg",
                },
                "spec.pdf",
                label,
                AttachmentStatus::Complete,
            )
            .with_size(size)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.content.attachment.last = format!("Clicked {name} size");
                cx.notify();
            })),
        )
    });

    let page = grid
        .page()
        .child(grid.section("Composer", [], view, cx, [composer]))
        .child(
            grid.section(
                "Status",
                [],
                view,
                cx,
                [
                    grid.row(
                        "Pending",
                        status_chip(
                            "att-status-pending",
                            "notes.md",
                            "Waiting",
                            AttachmentStatus::Pending,
                        ),
                    ),
                    grid.row(
                        "Uploading",
                        status_chip(
                            "att-status-uploading",
                            "assets.tar",
                            "Uploading",
                            AttachmentStatus::Uploading,
                        )
                        .progress(state.upload_progress),
                    ),
                    grid.row(
                        "Processing",
                        status_chip(
                            "att-status-processing",
                            "transcript.pdf",
                            "Indexing",
                            AttachmentStatus::Processing,
                        ),
                    ),
                    grid.row("Failed", failed_card),
                    grid.row(
                        "Complete",
                        Attachment::new()
                            .id("att-status-complete")
                            .status(AttachmentStatus::Complete)
                            .media(AttachmentMedia::new().child(Icon::new(Symbol::CircleCheck)))
                            .content(
                                AttachmentContent::new()
                                    .title(AttachmentTitle::new("release.pdf"))
                                    .description(AttachmentDescription::new("1.4 MB")),
                            ),
                    ),
                ],
            ),
        )
        .child(grid.section(
            "Preview",
            [],
            view,
            cx,
            [grid.row("Vertical", preview_card).py(px(8.))],
        ))
        .child(grid.section("Size", [], view, cx, sizes));

    let status = format!("{} items  ·  {}", state.items.len(), state.last);
    (status, page)
}

// ---------------------------------------------------------------------------
// 2. Message
// ---------------------------------------------------------------------------

struct MessageState {
    liked: bool,
    saved: bool,
    copies: usize,
    delivered: bool,
    align_end: bool,
    show_avatar: bool,
}

impl Default for MessageState {
    fn default() -> Self {
        Self {
            liked: false,
            saved: false,
            copies: 0,
            delivered: false,
            align_end: false,
            show_avatar: true,
        }
    }
}

fn render_message(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let colors = theme_colors(cx);
    let state = &view.content.message;

    let conversation =
        div().w_full().min_w_0().py(px(10.)).child(
            MessageGroup::new()
                .w_full()
                .child(
                    Message::new()
                        .avatar_slot(MessageAvatar::new().child(Avatar::new().name("Ada").size_8()))
                        .header(MessageHeader::new().child("Ada").child("09:12"))
                        .content(
                            MessageContent::new().bubble(
                                Bubble::new()
                                    .with_variant(BubbleVariant::Secondary)
                                    .child("Is the comparison build ready?"),
                            ),
                        )
                        .footer(MessageFooter::new().child("Read")),
                )
                .child(
                    Message::new().avatar_slot(MessageAvatar::new()).content(
                        MessageContent::new().bubble(
                            Bubble::new()
                                .with_variant(BubbleVariant::Muted)
                                .child("An empty avatar slot keeps grouped replies aligned."),
                        ),
                    ),
                )
                .child(
                    Message::new()
                        .alignment(MessageAlignment::End)
                        .avatar(Avatar::new().name("You").size_8())
                        .header(MessageHeader::new().child("You").child("09:14"))
                        .content(MessageContent::new().bubble(
                            Bubble::new().child("Yes — both windows share the same cases."),
                        ))
                        .footer(MessageFooter::new().child("Delivered")),
                ),
        );

    let actions = div().w_full().min_w_0().py(px(10.)).child(
        MessageGroup::new()
            .w_full()
            .child(
                Message::new()
                    .content(
                        MessageContent::new().bubble(
                            Bubble::new()
                                .with_variant(BubbleVariant::Secondary)
                                .child("Use footer actions for copy, like, and bookmark."),
                        ),
                    )
                    .footer(
                        MessageFooter::new()
                            .gap(px(4.))
                            .child(
                                Button::new("msg-copy")
                                    .ghost()
                                    .xsmall()
                                    .icon(Symbol::Copy)
                                    .tooltip("Copy message")
                                    .accessibility_label("Copy message")
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.content.message.copies += 1;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("msg-like")
                                    .ghost()
                                    .xsmall()
                                    .selected(state.liked)
                                    .icon(Symbol::Heart)
                                    .tooltip(if state.liked {
                                        "Unlike message"
                                    } else {
                                        "Like message"
                                    })
                                    .accessibility_label("Like message")
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.content.message.liked = !view.content.message.liked;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("msg-save")
                                    .ghost()
                                    .xsmall()
                                    .selected(state.saved)
                                    .icon(Symbol::Star)
                                    .tooltip(if state.saved {
                                        "Remove bookmark"
                                    } else {
                                        "Save message"
                                    })
                                    .accessibility_label("Save message")
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.content.message.saved = !view.content.message.saved;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                Message::new()
                    .alignment(MessageAlignment::End)
                    .content(
                        MessageContent::new().bubble(
                            Bubble::new()
                                .with_variant(if state.delivered {
                                    BubbleVariant::Filled
                                } else {
                                    BubbleVariant::Destructive
                                })
                                .child(if state.delivered {
                                    "Message delivered after retry."
                                } else {
                                    "Connection dropped before sending."
                                }),
                        ),
                    )
                    .footer(
                        MessageFooter::new()
                            .gap(px(6.))
                            .child(if state.delivered {
                                div().child("Delivered").into_any_element()
                            } else {
                                div()
                                    .text_color(colors.destructive)
                                    .child("Failed")
                                    .into_any_element()
                            })
                            .child(
                                Button::new("msg-retry")
                                    .text()
                                    .xsmall()
                                    .label(if state.delivered { "Fail" } else { "Retry" })
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.content.message.delivered =
                                            !view.content.message.delivered;
                                        cx.notify();
                                    })),
                            ),
                    ),
            ),
    );

    let slot_controls = control_bar()
        .child(
            Button::new("msg-flip-align")
                .outline()
                .small()
                .selected(state.align_end)
                .label(if state.align_end {
                    "Align: End"
                } else {
                    "Align: Start"
                })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.message.align_end = !view.content.message.align_end;
                    cx.notify();
                })),
        )
        .child(
            Button::new("msg-toggle-avatar")
                .outline()
                .small()
                .selected(state.show_avatar)
                .label(if state.show_avatar {
                    "Avatar: Shown"
                } else {
                    "Avatar: Empty slot"
                })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.message.show_avatar = !view.content.message.show_avatar;
                    cx.notify();
                })),
        );

    let live_alignment = if state.align_end {
        MessageAlignment::End
    } else {
        MessageAlignment::Start
    };
    let live_message = Message::new()
        .alignment(live_alignment)
        .avatar_slot(if state.show_avatar {
            MessageAvatar::new().child(Avatar::new().name("Kai").size_8())
        } else {
            MessageAvatar::new()
        })
        .header(MessageHeader::new().child("Kai").child("Now"))
        .content(
            MessageContent::new().bubble(
                Bubble::new()
                    .with_variant(if state.align_end {
                        BubbleVariant::Filled
                    } else {
                        BubbleVariant::Outline
                    })
                    .child("Slots follow the message alignment automatically."),
            ),
        )
        .footer(MessageFooter::new().child(if state.show_avatar {
            "With avatar"
        } else {
            "Empty avatar slot"
        }));

    let interactive = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .py(px(10.))
        .child(slot_controls)
        .child(live_message);

    let page = grid
        .page()
        .child(grid.section("Conversation", [], view, cx, [conversation]))
        .child(grid.section("Actions", [], view, cx, [actions]))
        .child(grid.section("Slots", [], view, cx, [interactive]));

    let status = format!(
        "Copies: {}  ·  Liked: {}  ·  Saved: {}",
        state.copies,
        if state.liked { "yes" } else { "no" },
        if state.saved { "yes" } else { "no" }
    );
    (status, page)
}

// ---------------------------------------------------------------------------
// 3. Message Scroller
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct ScrollerRow {
    id: usize,
    sent: bool,
    body: SharedString,
}

struct ScrollerState {
    entity: Option<Entity<MessageScrollerState>>,
    empty_entity: Option<Entity<MessageScrollerState>>,
    rows: Vec<ScrollerRow>,
    empty_rows: Vec<SharedString>,
    unread_index: usize,
    next_id: usize,
    show_scrollbar: bool,
    show_jump: bool,
}

impl ScrollerState {
    fn initial_rows() -> Vec<ScrollerRow> {
        (0..18)
            .map(|ix| ScrollerRow {
                id: ix + 1,
                sent: ix % 3 == 2,
                body: if ix % 4 == 0 {
                    format!(
                        "Row {} wraps across lines to exercise variable virtual heights.",
                        ix + 1
                    )
                    .into()
                } else {
                    format!("Conversation row {}", ix + 1).into()
                },
            })
            .collect()
    }
}

impl Default for ScrollerState {
    fn default() -> Self {
        Self {
            entity: None,
            empty_entity: None,
            rows: Self::initial_rows(),
            empty_rows: Vec::new(),
            unread_index: 12,
            next_id: 100,
            show_scrollbar: true,
            show_jump: true,
        }
    }
}

fn ensure_scrollers(view: &mut Comparison, cx: &mut Context<Comparison>) {
    if view.content.scroller.entity.is_none() {
        let count = view.content.scroller.rows.len();
        let entity = cx.new(|cx| MessageScrollerState::new(count, cx));
        cx.observe(&entity, |_, _, cx| cx.notify()).detach();
        view.content.scroller.entity = Some(entity);
    }
    if view.content.scroller.empty_entity.is_none() {
        let count = view.content.scroller.empty_rows.len();
        let entity = cx.new(|cx| MessageScrollerState::new(count, cx));
        cx.observe(&entity, |_, _, cx| cx.notify()).detach();
        view.content.scroller.empty_entity = Some(entity);
    }
}

fn render_message_scroller(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_scrollers(view, cx);
    let colors = theme_colors(cx);
    let state = &view.content.scroller;
    let entity = state
        .entity
        .clone()
        .expect("scroller state is initialized before render");
    let empty_entity = state
        .empty_entity
        .clone()
        .expect("empty scroller state is initialized before render");

    let following = entity.read(cx).is_following_tail();
    let scrolled_up = entity.read(cx).is_scrolled_up();
    let count = state.rows.len();
    let unread_index = state.unread_index;
    let show_scrollbar = state.show_scrollbar;
    let show_jump = state.show_jump;
    let rows = state.rows.clone();
    let empty_rows = state.empty_rows.clone();

    let controls = control_bar()
        .child(
            Button::new("ms-append")
                .primary()
                .small()
                .icon(Symbol::Plus)
                .label("Append")
                .on_click(cx.listener(|view, _, _, cx| {
                    let s = &mut view.content.scroller;
                    let id = s.next_id;
                    s.next_id += 1;
                    let n = s.rows.len() + 1;
                    s.rows.push(ScrollerRow {
                        id,
                        sent: true,
                        body: format!("Appended message {n}").into(),
                    });
                    if let Some(entity) = &s.entity {
                        entity.update(cx, |sc, cx| {
                            let _ = sc.append(1, cx);
                        });
                    }
                    cx.notify();
                })),
        )
        .child(
            Button::new("ms-prepend")
                .outline()
                .small()
                .label("Prepend 3")
                .on_click(cx.listener(|view, _, _, cx| {
                    let s = &mut view.content.scroller;
                    let start = s.next_id;
                    s.next_id += 3;
                    let earlier = (0..3).map(|i| ScrollerRow {
                        id: start + i,
                        sent: false,
                        body: format!("Earlier history {}", i + 1).into(),
                    });
                    s.rows.splice(0..0, earlier);
                    s.unread_index += 3;
                    if let Some(entity) = &s.entity {
                        entity.update(cx, |sc, cx| {
                            let _ = sc.prepend(3, cx);
                        });
                    }
                    cx.notify();
                })),
        )
        .child(
            Button::new("ms-unread")
                .outline()
                .small()
                .label("To unread")
                .on_click(cx.listener(|view, _, _, cx| {
                    let unread = view.content.scroller.unread_index;
                    if let Some(entity) = &view.content.scroller.entity {
                        entity.update(cx, |sc, cx| {
                            let _ = sc.scroll_to_item(unread, cx);
                        });
                    }
                    cx.notify();
                })),
        )
        .child(
            Button::new("ms-latest")
                .outline()
                .small()
                .label("Latest")
                .on_click(cx.listener(|view, _, _, cx| {
                    if let Some(entity) = &view.content.scroller.entity {
                        entity.update(cx, |sc, cx| sc.scroll_to_end(cx));
                    }
                    cx.notify();
                })),
        )
        .child(
            Button::new("ms-reset")
                .ghost()
                .small()
                .label("Reset")
                .on_click(cx.listener(|view, _, _, cx| {
                    let s = &mut view.content.scroller;
                    s.rows = ScrollerState::initial_rows();
                    s.unread_index = 12;
                    let len = s.rows.len();
                    if let Some(entity) = &s.entity {
                        entity.update(cx, |sc, cx| sc.reset(len, cx));
                    }
                    cx.notify();
                })),
        )
        .child(
            Button::new("ms-scrollbar")
                .outline()
                .small()
                .selected(show_scrollbar)
                .label("Scrollbar")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.scroller.show_scrollbar = !view.content.scroller.show_scrollbar;
                    cx.notify();
                })),
        )
        .child(
            Button::new("ms-jump-toggle")
                .outline()
                .small()
                .selected(show_jump)
                .label("Jump button")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.scroller.show_jump = !view.content.scroller.show_jump;
                    cx.notify();
                })),
        );

    let thread_box = full_panel(cx).child(controls).child(
        div()
            .w_full()
            .h(px(260.))
            .border_1()
            .border_color(colors.border)
            .flex()
            .flex_col()
            .child(
                MessageScroller::new("content-message-scroller", entity, move |ix, _, _| {
                    let Some(entry) = rows.get(ix) else {
                        return div().into_any_element();
                    };
                    let bubble = Bubble::new()
                        .with_variant(if entry.sent {
                            BubbleVariant::Filled
                        } else {
                            BubbleVariant::Secondary
                        })
                        .child(entry.body.clone());
                    let message = Message::new()
                        .id(("ms-row", entry.id))
                        .alignment(if entry.sent {
                            MessageAlignment::End
                        } else {
                            MessageAlignment::Start
                        })
                        .content(MessageContent::new().bubble(bubble));
                    if ix == unread_index {
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                Marker::new()
                                    .with_variant(MarkerVariant::Separator)
                                    .content(MarkerContent::new().text("Unread")),
                            )
                            .child(message)
                            .into_any_element()
                    } else {
                        message.into_any_element()
                    }
                })
                .scrollbar(show_scrollbar)
                .jump_button(show_jump)
                .with_jump_button_label("Jump to latest")
                .with_content_style(StyleRefinement::default().p(px(10.)))
                .with_row_style(StyleRefinement::default().pb(px(6.))),
            ),
    );

    let empty_count = empty_rows.len();
    let empty_controls = control_bar()
        .child(
            Button::new("ms-empty-add")
                .outline()
                .small()
                .icon(Symbol::Plus)
                .label("Add row")
                .on_click(cx.listener(|view, _, _, cx| {
                    let s = &mut view.content.scroller;
                    let n = s.empty_rows.len() + 1;
                    s.empty_rows.push(format!("Dynamic item {n}").into());
                    if let Some(entity) = &s.empty_entity {
                        entity.update(cx, |sc, cx| {
                            let _ = sc.append(1, cx);
                        });
                    }
                    cx.notify();
                })),
        )
        .child(
            Button::new("ms-empty-clear")
                .ghost()
                .small()
                .disabled(empty_count == 0)
                .label("Clear")
                .on_click(cx.listener(|view, _, _, cx| {
                    let s = &mut view.content.scroller;
                    s.empty_rows.clear();
                    if let Some(entity) = &s.empty_entity {
                        entity.update(cx, |sc, cx| sc.reset(0, cx));
                    }
                    cx.notify();
                })),
        );

    let empty_box = full_panel(cx).child(empty_controls).child(
        div()
            .w_full()
            .h(px(120.))
            .border_1()
            .border_color(colors.border)
            .flex()
            .flex_col()
            .child(
                MessageScroller::new("content-empty-scroller", empty_entity, move |ix, _, _| {
                    let text = empty_rows.get(ix).cloned().unwrap_or_else(|| "Item".into());
                    Message::new()
                        .content(
                            MessageContent::new().bubble(
                                Bubble::new()
                                    .with_variant(BubbleVariant::Outline)
                                    .child(text),
                            ),
                        )
                        .into_any_element()
                })
                .with_content_style(StyleRefinement::default().p(px(8.)))
                .with_row_style(StyleRefinement::default().pb(px(4.))),
            ),
    );

    let page = grid
        .page()
        .child(grid.section("Thread", [], view, cx, [thread_box]))
        .child(grid.section("Empty to populated", [], view, cx, [empty_box]));

    let tail = if scrolled_up {
        "Scrolled up"
    } else if following {
        "Following tail"
    } else {
        "At bottom"
    };
    (format!("{count} rows  ·  {tail}"), page)
}

// ---------------------------------------------------------------------------
// 4. Live Region
// ---------------------------------------------------------------------------

struct LiveRegionState {
    saved: usize,
    filter_step: usize,
    error: Option<SharedString>,
    hidden_pings: usize,
}

impl Default for LiveRegionState {
    fn default() -> Self {
        Self {
            saved: 0,
            filter_step: 0,
            error: None,
            hidden_pings: 0,
        }
    }
}

fn render_live_region(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let colors = theme_colors(cx);
    let state = &view.content.live_region;

    let save_text: SharedString = match state.saved {
        0 => "Not saved yet".into(),
        1 => "Saved once".into(),
        n => format!("Saved {n} times").into(),
    };
    let filter_counts = [12usize, 5, 1, 0];
    let matches = filter_counts[state.filter_step % filter_counts.len()];
    let filter_text: SharedString = match matches {
        0 => "No matching results".into(),
        1 => "1 matching result".into(),
        n => format!("{n} matching results").into(),
    };
    let error_text: SharedString = state.error.clone().unwrap_or_default();
    let hidden_text: SharedString = if state.hidden_pings == 0 {
        SharedString::default()
    } else {
        format!("Background sync #{}", state.hidden_pings).into()
    };

    let polite_save = control_bar()
        .child(
            Button::new("lr-save-btn")
                .primary()
                .small()
                .label("Save")
                .on_click(cx.listener(|view, _, _, cx| {
                    let s = &mut view.content.live_region;
                    s.saved += 1;
                    s.error = None;
                    cx.notify();
                })),
        )
        .child(
            Button::new("lr-save-reset")
                .ghost()
                .small()
                .disabled(state.saved == 0)
                .label("Reset")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.live_region.saved = 0;
                    cx.notify();
                })),
        )
        .child(LiveRegion::new("lr-save-region", save_text).text_color(colors.muted_foreground));

    let polite_results = control_bar()
        .child(
            Button::new("lr-filter-btn")
                .outline()
                .small()
                .label("Cycle filter")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.live_region.filter_step += 1;
                    cx.notify();
                })),
        )
        .child(LiveRegion::new("lr-results-region", filter_text).text_color(colors.foreground));

    let assertive_error = control_bar()
        .child(
            Button::new("lr-error-btn")
                .danger()
                .small()
                .label("Fail save")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.live_region.error = Some("Save failed: storage full".into());
                    cx.notify();
                })),
        )
        .child(
            Button::new("lr-error-clear")
                .outline()
                .small()
                .disabled(state.error.is_none())
                .label("Clear")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.live_region.error = None;
                    cx.notify();
                })),
        )
        .child(
            LiveRegion::new("lr-error-region", error_text)
                .assertive()
                .text_color(colors.destructive),
        );

    let hidden_row = control_bar()
        .child(
            Button::new("lr-hidden-btn")
                .outline()
                .small()
                .label("Ping hidden")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.live_region.hidden_pings += 1;
                    cx.notify();
                })),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(colors.muted_foreground)
                .child(format!("{} hidden announcements", state.hidden_pings)),
        )
        .child(
            LiveRegion::new("lr-hidden-region", hidden_text)
                .absolute()
                .size_0()
                .overflow_hidden(),
        );

    let page = grid
        .page()
        .child(grid.section(
            "Polite",
            [],
            view,
            cx,
            [
                grid.row("Save", polite_save),
                grid.row("Results", polite_results),
            ],
        ))
        .child(grid.section(
            "Assertive",
            [],
            view,
            cx,
            [grid.row("Alert", assertive_error)],
        ))
        .child(grid.section(
            "Visually hidden",
            [],
            view,
            cx,
            [grid.row("SR only", hidden_row)],
        ));

    let alert = if state.error.is_some() {
        "Alert active"
    } else {
        "No alert"
    };
    (format!("Saved {}  ·  {alert}", state.saved), page)
}

// ---------------------------------------------------------------------------
// 5. Label
// ---------------------------------------------------------------------------

struct LabelState {
    query: SharedString,
    input: Option<Entity<InputState>>,
    _subscription: Option<Subscription>,
    prefix: bool,
    masked: bool,
}

impl Default for LabelState {
    fn default() -> Self {
        Self {
            query: "line".into(),
            input: None,
            _subscription: None,
            prefix: false,
            masked: false,
        }
    }
}

fn ensure_label_input(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
) -> Entity<InputState> {
    if let Some(input) = &view.content.label.input {
        return input.clone();
    }
    let initial = view.content.label.query.clone();
    let input = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Highlight query")
            .default_value(initial)
    });
    let sub = cx.subscribe(&input, |view, entity, event: &InputEvent, cx| {
        if let InputEvent::Change = event {
            view.content.label.query = entity.read(cx).value();
            cx.notify();
        }
    });
    view.content.label.input = Some(input.clone());
    view.content.label._subscription = Some(sub);
    input
}

fn render_label(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let input = ensure_label_input(view, window, cx);
    let state = &view.content.label;
    let query = state.query.clone();
    let prefix = state.prefix;
    let masked = state.masked;
    let highlight = if prefix {
        HighlightsMatch::Prefix(query.clone())
    } else {
        HighlightsMatch::Full(query.clone())
    };

    let mask_row = control_bar()
        .child(
            Label::new("sk-live-8492-token")
                .id("lbl-token")
                .masked(masked),
        )
        .child(
            Button::new("lbl-mask-btn")
                .ghost()
                .xsmall()
                .icon(if masked { Symbol::Eye } else { Symbol::EyeOff })
                .tooltip(if masked { "Reveal value" } else { "Mask value" })
                .accessibility_label(if masked { "Reveal value" } else { "Mask value" })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.label.masked = !view.content.label.masked;
                    cx.notify();
                })),
        );

    let preset_btn = |id: &'static str, text: &'static str, input_ref: Entity<InputState>| {
        Button::new(id)
            .outline()
            .xsmall()
            .selected(query.as_ref() == text)
            .label(if text.is_empty() { "Clear" } else { text })
            .on_click(cx.listener(move |view, _, window, cx| {
                view.content.label.query = text.into();
                input_ref.update(cx, |s, cx| s.set_value(text, window, cx));
                cx.notify();
            }))
    };

    let highlight_panel = full_panel(cx)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.))
                .child(div().flex_1().min_w(px(140.)).child(Input::new(&input)))
                .child(
                    Button::new("lbl-prefix-btn")
                        .outline()
                        .small()
                        .selected(prefix)
                        .label(if prefix { "Prefix" } else { "Full" })
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.content.label.prefix = !view.content.label.prefix;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("lbl-mask-toggle")
                        .outline()
                        .small()
                        .selected(masked)
                        .label("Mask")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.content.label.masked = !view.content.label.masked;
                            cx.notify();
                        })),
                ),
        )
        .child(
            control_bar()
                .child(preset_btn("lbl-pre-line", "line", input.clone()))
                .child(preset_btn("lbl-pre-sys", "sys", input.clone()))
                .child(preset_btn("lbl-pre-cjk", "中文", input.clone()))
                .child(preset_btn("lbl-pre-clear", "", input)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    Label::new("Line, outline, underline")
                        .id("lbl-match-1")
                        .highlights(highlight.clone())
                        .masked(masked),
                )
                .child(
                    Label::new("System line language")
                        .id("lbl-match-2")
                        .highlights(highlight.clone())
                        .masked(masked),
                )
                .child(
                    Label::new("AAA中文BB line")
                        .id("lbl-match-3")
                        .highlights(highlight)
                        .masked(masked),
                ),
        );

    let page = grid
        .page()
        .child(
            grid.section(
                "Hierarchy",
                [],
                view,
                cx,
                [
                    grid.row("Plain", Label::new("Primary label text").id("lbl-plain")),
                    grid.row(
                        "Secondary",
                        Label::new("Workspace name")
                            .id("lbl-secondary")
                            .secondary("Optional"),
                    ),
                    grid.row(
                        "Semibold",
                        Label::new("Owner role")
                            .id("lbl-semibold")
                            .font_weight(FontWeight::SEMIBOLD)
                            .secondary("Admin"),
                    ),
                    grid.row("Masked", mask_row),
                ],
            ),
        )
        .child(grid.section("Highlights", [], view, cx, [highlight_panel]))
        .child(
            grid.section(
                "Alignment",
                [],
                view,
                cx,
                [
                    grid.row(
                        "Start",
                        Label::new("Start aligned").id("lbl-start").w_full(),
                    ),
                    grid.row(
                        "Center",
                        Label::new("Center aligned")
                            .id("lbl-center")
                            .w_full()
                            .text_center(),
                    ),
                    grid.row(
                        "End",
                        Label::new("End aligned")
                            .id("lbl-end")
                            .w_full()
                            .text_right(),
                    ),
                ],
            ),
        );

    let mode = if prefix { "Prefix" } else { "Full" };
    let status = format!("Match: {mode}  ·  Query: \"{query}\"");
    (status, page)
}

// ---------------------------------------------------------------------------
// 6. Text View
// ---------------------------------------------------------------------------

const INITIAL_MARKDOWN: &str = "\
### Release notes

Rich text supports *emphasis*, **strong**, `inline code`, [tokens](#tokens), and [notes](#notes).

- [x] Verify light and dark tokens
- [ ] Toggle a task checkbox
- [ ] Click a link without leaving the app

> Quote block styled by the active theme.

```rust
let ok = true;
```";

const HTML_SUMMARY: &str = "\
<h4>HTML summary</h4>\
<p>Supports <strong>bold</strong>, <em>italic</em>, and <code>inline code</code>.</p>\
<ul><li>Compact markup</li><li>Same selectable renderer</li></ul>";

const HTML_DETAILS: &str = "\
<h4>HTML details</h4>\
<p>Second snippet toggled by button.</p>\
<blockquote>Quoted paragraph from HTML source.</blockquote>";

struct TextViewDemoState {
    markdown: String,
    last_link: String,
    toggles: usize,
    selectable: bool,
    clamped: bool,
    html_details: bool,
}

impl Default for TextViewDemoState {
    fn default() -> Self {
        Self {
            markdown: INITIAL_MARKDOWN.to_owned(),
            last_link: "None".to_owned(),
            toggles: 0,
            selectable: true,
            clamped: false,
            html_details: false,
        }
    }
}

fn apply_task_toggle(source: &str, range: std::ops::Range<usize>, checked: bool) -> Option<String> {
    if range.end > source.len()
        || !source.is_char_boundary(range.start)
        || !source.is_char_boundary(range.end)
    {
        return None;
    }
    let marker = if checked { "[x]" } else { "[ ]" };
    let mut updated = String::with_capacity(source.len());
    updated.push_str(&source[..range.start]);
    updated.push_str(marker);
    updated.push_str(&source[range.end..]);
    Some(updated)
}

fn render_text_view(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.content.text_view;
    let selectable = state.selectable;
    let clamped = state.clamped;
    let html_details = state.html_details;
    let weak_link = cx.weak_entity();
    let weak_task = cx.weak_entity();

    let md_controls = control_bar()
        .child(
            Button::new("tv-selectable")
                .outline()
                .small()
                .selected(selectable)
                .label("Selectable")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.text_view.selectable = !view.content.text_view.selectable;
                    cx.notify();
                })),
        )
        .child(
            Button::new("tv-clamp")
                .outline()
                .small()
                .selected(clamped)
                .label("Clamp 4 lines")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.text_view.clamped = !view.content.text_view.clamped;
                    cx.notify();
                })),
        )
        .child(
            Button::new("tv-reset")
                .ghost()
                .small()
                .label("Reset")
                .on_click(cx.listener(|view, _, _, cx| {
                    let s = &mut view.content.text_view;
                    s.markdown = INITIAL_MARKDOWN.to_owned();
                    s.last_link = "None".to_owned();
                    s.toggles = 0;
                    s.clamped = false;
                    cx.notify();
                })),
        );

    let md_view = TextView::markdown("content-tv-markdown", state.markdown.clone())
        .selectable(selectable)
        .when(clamped, |view| view.max_lines(4))
        .on_link_click(move |url, _, _, cx| {
            let target = url.to_string();
            let _ = weak_link.update(cx, |view, cx| {
                view.content.text_view.last_link = target;
                cx.notify();
            });
        })
        .on_task_toggle(move |event: &TaskToggleEvent, _, cx| {
            let range = event.marker_range();
            let checked = event.checked();
            let _ = weak_task.update(cx, |view, cx| {
                let s = &mut view.content.text_view;
                if let Some(next) = apply_task_toggle(&s.markdown, range, checked) {
                    s.markdown = next;
                    s.toggles += 1;
                    cx.notify();
                }
            });
        });

    let md_panel = full_panel(cx).child(md_controls).child(md_view);

    let html_controls = control_bar()
        .child(
            Button::new("tv-html-summary")
                .outline()
                .small()
                .selected(!html_details)
                .label("Summary")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.text_view.html_details = false;
                    cx.notify();
                })),
        )
        .child(
            Button::new("tv-html-details")
                .outline()
                .small()
                .selected(html_details)
                .label("Details")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.text_view.html_details = true;
                    cx.notify();
                })),
        );

    let html_source = if html_details {
        HTML_DETAILS
    } else {
        HTML_SUMMARY
    };
    let html_panel = full_panel(cx)
        .child(html_controls)
        .child(TextView::html("content-tv-html", html_source).selectable(selectable));

    let plain_panel = full_panel(cx).child(base::SelectableText::new(
        "content-tv-selectable",
        "Drag across lines to select plain text.\nNo Markdown parsing runs here.\nCopy preserves all three lines.",
    ));

    let page = grid
        .page()
        .child(grid.section("Markdown", [], view, cx, [md_panel]))
        .child(grid.section("HTML", [], view, cx, [html_panel]))
        .child(grid.section("Selectable text", [], view, cx, [plain_panel]));

    let status = format!("Toggles: {}  ·  Link: {}", state.toggles, state.last_link);
    (status, page)
}

// ---------------------------------------------------------------------------
// 7. Kbd
// ---------------------------------------------------------------------------

const KBD_PRESETS: [(&str, &str); 5] = [
    ("Search", "cmd-k"),
    ("Command", "ctrl-shift-p"),
    ("Save", "cmd-s"),
    ("Dismiss", "escape"),
    ("Next field", "tab"),
];

struct KbdState {
    preset: usize,
    outlined: bool,
    framed: bool,
}

impl Default for KbdState {
    fn default() -> Self {
        Self {
            preset: 0,
            outlined: false,
            framed: true,
        }
    }
}

fn parse_kbd(spec: &'static str) -> Kbd {
    Kbd::new(Keystroke::parse(spec).expect("valid static keystroke literal"))
}

fn render_kbd(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.content.kbd;
    let (preset_name, preset_spec) = KBD_PRESETS[state.preset % KBD_PRESETS.len()];

    let mut live_kbd = parse_kbd(preset_spec).appearance(state.framed);
    if state.outlined {
        live_kbd = live_kbd.outline();
    }

    let interactive_controls = control_bar()
        .child(
            Button::new("kbd-next")
                .primary()
                .small()
                .label("Next shortcut")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.kbd.preset = (view.content.kbd.preset + 1) % KBD_PRESETS.len();
                    cx.notify();
                })),
        )
        .child(
            Button::new("kbd-outline")
                .outline()
                .small()
                .selected(state.outlined)
                .label("Outline")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.kbd.outlined = !view.content.kbd.outlined;
                    cx.notify();
                })),
        )
        .child(
            Button::new("kbd-appearance")
                .outline()
                .small()
                .selected(state.framed)
                .label("Frame")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.kbd.framed = !view.content.kbd.framed;
                    cx.notify();
                })),
        );

    let preview = control_bar().child(preset_name).child(live_kbd);

    let page = grid
        .page()
        .child(
            grid.section(
                "Shortcuts",
                [],
                view,
                cx,
                [
                    grid.row(
                        "Default",
                        control_bar()
                            .child(parse_kbd("cmd-k"))
                            .child(parse_kbd("ctrl-shift-p"))
                            .child(parse_kbd("cmd-s"))
                            .child(parse_kbd("escape"))
                            .child(parse_kbd("backspace"))
                            .child(parse_kbd("enter")),
                    ),
                    grid.row(
                        "Outline",
                        control_bar()
                            .child(parse_kbd("cmd-k").outline())
                            .child(parse_kbd("ctrl-shift-p").outline())
                            .child(parse_kbd("enter").outline())
                            .child(parse_kbd("escape").outline()),
                    ),
                    grid.row(
                        "Bare",
                        control_bar()
                            .child(parse_kbd("cmd-k").appearance(false))
                            .child(parse_kbd("tab").appearance(false))
                            .child(parse_kbd("escape").appearance(false)),
                    ),
                    grid.row(
                        "Label",
                        control_bar()
                            .child(Kbd::label("Esc"))
                            .child(Kbd::label("⌘1–9"))
                            .child(Kbd::label("↑↓"))
                            .child(Kbd::label("Enter / Tab").outline()),
                    ),
                ],
            ),
        )
        .child(grid.section(
            "Interactive",
            [],
            view,
            cx,
            [
                grid.row("Controls", interactive_controls),
                grid.row("Preview", preview),
            ],
        ));

    let style_label = if !state.framed {
        "Bare"
    } else if state.outlined {
        "Outline"
    } else {
        "Default"
    };
    (
        format!("{preset_name} ({preset_spec})  ·  {style_label}"),
        page,
    )
}

// ---------------------------------------------------------------------------
// 8. Icon
// ---------------------------------------------------------------------------

const ICON_CATALOG: [(&str, Symbol); 12] = [
    ("Search", Symbol::Search),
    ("Info", Symbol::Info),
    ("Bell", Symbol::Bell),
    ("Star", Symbol::Star),
    ("Heart", Symbol::Heart),
    ("Bookmark", Symbol::Bookmark),
    ("Calendar", Symbol::Calendar),
    ("Clock", Symbol::Clock),
    ("Folder", Symbol::Folder),
    ("Settings", Symbol::Settings),
    ("Sparkles", Symbol::Sparkles),
    ("Globe", Symbol::Globe),
];

struct IconState {
    selected: usize,
    quarter_turns: u8,
    entity_view: Option<Entity<Icon>>,
}

impl Default for IconState {
    fn default() -> Self {
        Self {
            selected: 0,
            quarter_turns: 0,
            entity_view: None,
        }
    }
}

fn render_icon(view: &mut Comparison, cx: &mut Context<Comparison>, grid: Grid) -> (String, Div) {
    if view.content.icon.entity_view.is_none() {
        let entity = Icon::new(Symbol::Compass).large().view(cx);
        view.content.icon.entity_view = Some(entity);
    }
    let colors = theme_colors(cx);
    let state = &view.content.icon;
    let selected_idx = state.selected % ICON_CATALOG.len();
    let (selected_name, selected_symbol) = ICON_CATALOG[selected_idx];
    let degrees = u16::from(state.quarter_turns % 4) * 90;
    let angle = radians(f32::from(state.quarter_turns % 4) * std::f32::consts::FRAC_PI_2);
    let entity_view = state
        .entity_view
        .clone()
        .expect("icon entity view is initialized before render");

    let picker = div()
        .w_full()
        .py(px(10.))
        .flex()
        .flex_wrap()
        .gap(px(6.))
        .children(
            ICON_CATALOG
                .into_iter()
                .enumerate()
                .map(|(ix, (name, sym))| {
                    Button::new(("icon-pick", ix))
                        .outline()
                        .small()
                        .selected(ix == selected_idx)
                        .icon(sym)
                        .tooltip(name)
                        .accessibility_label(name)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.content.icon.selected = ix;
                            cx.notify();
                        }))
                }),
        );

    let sizes = [
        ("XSmall", Size::XSmall),
        ("Small", Size::Small),
        ("Medium", Size::Medium),
        ("Large", Size::Large),
        ("32 px", Size::Size(px(32.))),
    ]
    .into_iter()
    .map(|(label, size)| {
        let icon = named_icon(
            Icon::new(selected_symbol).with_size(size),
            format!("icon-size-{label}"),
            format!("{selected_name} ({label})"),
        );
        grid.row(label, icon)
    });

    let rotate_row = control_bar()
        .child(
            Button::new("icon-rotate")
                .outline()
                .small()
                .icon(Symbol::RotateCw)
                .label("Rotate 90°")
                .tooltip("Rotate icon 90 degrees")
                .accessibility_label("Rotate icon 90 degrees")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.icon.quarter_turns = (view.content.icon.quarter_turns + 1) % 4;
                    cx.notify();
                })),
        )
        .child(
            Button::new("icon-rotate-reset")
                .ghost()
                .small()
                .disabled(degrees == 0)
                .label("Reset")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.icon.quarter_turns = 0;
                    cx.notify();
                })),
        )
        .child(named_icon(
            Icon::new(selected_symbol).large().rotate(angle),
            "icon-rotated-preview",
            format!("{selected_name} rotated {degrees} degrees"),
        ))
        .child(
            div()
                .text_size(px(12.))
                .text_color(colors.muted_foreground)
                .child(format!("{degrees}°")),
        );

    let tones_row = control_bar()
        .child(named_icon(
            Icon::new(selected_symbol)
                .large()
                .text_color(colors.foreground),
            "icon-tone-fg",
            format!("{selected_name} foreground"),
        ))
        .child(named_icon(
            Icon::new(selected_symbol)
                .large()
                .text_color(colors.muted_foreground),
            "icon-tone-muted",
            format!("{selected_name} muted"),
        ))
        .child(named_icon(
            Icon::new(selected_symbol)
                .large()
                .text_color(colors.primary),
            "icon-tone-primary",
            format!("{selected_name} primary"),
        ))
        .child(named_icon(
            Icon::new(selected_symbol)
                .large()
                .text_color(colors.destructive),
            "icon-tone-destructive",
            format!("{selected_name} destructive"),
        ));

    let svg_bytes = asset_svg_bytes(selected_symbol, colors.primary);
    let bytes_row = control_bar()
        .child(named_icon(
            Icon::default().data(&svg_bytes).large().rotate(angle),
            "icon-bytes-preview",
            format!("{selected_name} SVG bytes"),
        ))
        .child(
            div()
                .text_size(px(12.))
                .text_color(colors.muted_foreground)
                .child("Entity view:"),
        )
        .child(entity_view);

    let page = grid
        .page()
        .child(grid.section("Picker", [], view, cx, [picker]))
        .child(grid.section("Size", [], view, cx, sizes))
        .child(grid.section(
            "Transform & Source",
            [],
            view,
            cx,
            [
                grid.row("Rotate", rotate_row),
                grid.row("Color", tones_row),
                grid.row("SVG bytes", bytes_row),
            ],
        ));

    (format!("{selected_name}  ·  {degrees}°"), page)
}

// ---------------------------------------------------------------------------
// 9. Bubble
// ---------------------------------------------------------------------------

struct BubbleState {
    likes: usize,
    liked: bool,
    sparkles: usize,
    sparkled: bool,
    reaction_top: bool,
    align_end: bool,
}

impl Default for BubbleState {
    fn default() -> Self {
        Self {
            likes: 2,
            liked: false,
            sparkles: 1,
            sparkled: false,
            reaction_top: false,
            align_end: false,
        }
    }
}

fn render_bubble(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.content.bubble;

    let variants = [
        ("Filled", BubbleVariant::Filled, "Primary outgoing bubble."),
        (
            "Secondary",
            BubbleVariant::Secondary,
            "Neutral incoming bubble.",
        ),
        ("Muted", BubbleVariant::Muted, "Lower-emphasis muted note."),
        ("Tinted", BubbleVariant::Tinted, "Softly tinted primary."),
        ("Outline", BubbleVariant::Outline, "Bordered surface."),
        (
            "Destructive",
            BubbleVariant::Destructive,
            "Failed delivery.",
        ),
        ("Ghost", BubbleVariant::Ghost, "Unframed full-width text."),
    ]
    .into_iter()
    .map(|(label, variant, text)| {
        grid.row(
            label,
            Bubble::new()
                .alignment(MessageAlignment::Start)
                .with_variant(variant)
                .child(text),
        )
        .py(px(4.))
    });

    let alignment_box = div().w_full().min_w_0().py(px(10.)).child(
        BubbleGroup::new()
            .w_full()
            .child(
                Bubble::new()
                    .alignment(MessageAlignment::Start)
                    .with_variant(BubbleVariant::Secondary)
                    .child("Start-aligned incoming message."),
            )
            .child(
                Bubble::new()
                    .alignment(MessageAlignment::End)
                    .child("End-aligned outgoing reply."),
            ),
    );

    let reaction_controls = control_bar()
        .child(
            Button::new("bubble-side-toggle")
                .outline()
                .small()
                .selected(state.reaction_top)
                .label(if state.reaction_top {
                    "Side: Top"
                } else {
                    "Side: Bottom"
                })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.bubble.reaction_top = !view.content.bubble.reaction_top;
                    cx.notify();
                })),
        )
        .child(
            Button::new("bubble-align-toggle")
                .outline()
                .small()
                .selected(state.align_end)
                .label(if state.align_end {
                    "Align: End"
                } else {
                    "Align: Start"
                })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.bubble.align_end = !view.content.bubble.align_end;
                    cx.notify();
                })),
        );

    let reactions_side = if state.reaction_top {
        BubbleReactionSide::Top
    } else {
        BubbleReactionSide::Bottom
    };
    let reaction_bubble = Bubble::new()
        .alignment(if state.align_end {
            MessageAlignment::End
        } else {
            MessageAlignment::Start
        })
        .with_variant(BubbleVariant::Outline)
        .child("Click a reaction below to toggle your vote.")
        .reactions(
            BubbleReactions::new()
                .side(reactions_side)
                .action(
                    Button::new("bubble-react-like")
                        .ghost()
                        .small()
                        .selected(state.liked)
                        .icon(Symbol::Heart)
                        .label(state.likes.to_string())
                        .tooltip("Toggle like")
                        .accessibility_label("Toggle like")
                        .on_click(cx.listener(|view, _, _, cx| {
                            let s = &mut view.content.bubble;
                            s.liked = !s.liked;
                            if s.liked {
                                s.likes += 1;
                            } else {
                                s.likes = s.likes.saturating_sub(1);
                            }
                            cx.notify();
                        })),
                )
                .action(
                    Button::new("bubble-react-sparkle")
                        .ghost()
                        .small()
                        .selected(state.sparkled)
                        .icon(Symbol::Sparkles)
                        .label(state.sparkles.to_string())
                        .tooltip("Toggle celebrate")
                        .accessibility_label("Toggle celebrate")
                        .on_click(cx.listener(|view, _, _, cx| {
                            let s = &mut view.content.bubble;
                            s.sparkled = !s.sparkled;
                            if s.sparkled {
                                s.sparkles += 1;
                            } else {
                                s.sparkles = s.sparkles.saturating_sub(1);
                            }
                            cx.notify();
                        })),
                ),
        );

    let reactions_box = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(14.))
        .py(px(12.))
        .child(reaction_controls)
        .child(div().w_full().py(px(10.)).child(reaction_bubble));

    let group_box = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .py(px(10.))
        .child(
            BubbleGroup::new()
                .w_full()
                .child(
                    Bubble::new()
                        .alignment(MessageAlignment::Start)
                        .with_variant(BubbleVariant::Secondary)
                        .child("First grouped note."),
                )
                .child(
                    Bubble::new()
                        .alignment(MessageAlignment::Start)
                        .with_variant(BubbleVariant::Secondary)
                        .child("Second note from the same sender."),
                ),
        )
        .child(
            BubbleGroup::new()
                .w_full()
                .child(
                    Bubble::new()
                        .alignment(MessageAlignment::End)
                        .child("First reply."),
                )
                .child(
                    Bubble::new()
                        .alignment(MessageAlignment::End)
                        .child("Follow-up reply."),
                ),
        );

    let page = grid
        .page()
        .child(grid.section("Variant", [], view, cx, variants))
        .child(grid.section("Alignment", [], view, cx, [alignment_box]))
        .child(grid.section("Reactions", [], view, cx, [reactions_box]))
        .child(grid.section("Group", [], view, cx, [group_box]));

    let side = if state.reaction_top { "Top" } else { "Bottom" };
    let status = format!(
        "Likes: {}  ·  Sparkles: {}  ·  Side: {side}",
        state.likes, state.sparkles
    );
    (status, page)
}

// ---------------------------------------------------------------------------
// 10. Image
// ---------------------------------------------------------------------------

const IMAGE_ASSETS: [(&str, Symbol); 4] = [
    ("Image", Symbol::Image),
    ("Compass", Symbol::Compass),
    ("Layers", Symbol::Layers),
    ("Sparkles", Symbol::Sparkles),
];

const IMAGE_FIT_COUNT: usize = 5;

fn image_fit(ix: usize) -> (&'static str, ObjectFit) {
    match ix % IMAGE_FIT_COUNT {
        0 => ("Contain", ObjectFit::Contain),
        1 => ("Cover", ObjectFit::Cover),
        2 => ("Fill", ObjectFit::Fill),
        3 => ("ScaleDown", ObjectFit::ScaleDown),
        _ => ("None", ObjectFit::None),
    }
}

#[derive(Default)]
struct ImageState {
    asset: usize,
    fit: usize,
    grayscale: bool,
    force_fallback: bool,
}

fn render_image(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let colors = theme_colors(cx);
    let state = &view.content.image;
    let asset_idx = state.asset % IMAGE_ASSETS.len();
    let fit_idx = state.fit % IMAGE_FIT_COUNT;
    let (asset_name, asset_symbol) = IMAGE_ASSETS[asset_idx];
    let (fit_name, fit_mode) = image_fit(fit_idx);
    let preview_image = asset_image(asset_symbol, colors.primary);
    let fallback_color = colors.muted_foreground;

    let asset_controls = control_bar()
        .children(
            IMAGE_ASSETS
                .into_iter()
                .enumerate()
                .map(|(ix, (name, sym))| {
                    Button::new(("img-asset", ix))
                        .outline()
                        .small()
                        .selected(ix == asset_idx)
                        .icon(sym)
                        .label(name)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.content.image.asset = ix;
                            view.content.image.force_fallback = false;
                            cx.notify();
                        }))
                }),
        )
        .child(
            Button::new("img-grayscale")
                .outline()
                .small()
                .selected(state.grayscale)
                .label("Grayscale")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.image.grayscale = !view.content.image.grayscale;
                    cx.notify();
                })),
        )
        .child(
            Button::new("img-fallback-toggle")
                .outline()
                .small()
                .selected(state.force_fallback)
                .label("Fallback")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.image.force_fallback = !view.content.image.force_fallback;
                    cx.notify();
                })),
        );

    let fit_controls = control_bar().children((0..IMAGE_FIT_COUNT).map(|ix| {
        let (name, _) = image_fit(ix);
        Button::new(("img-fit", ix))
            .outline()
            .xsmall()
            .selected(ix == fit_idx)
            .label(name)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.content.image.fit = ix;
                cx.notify();
            }))
    }));

    let preview_element = if state.force_fallback {
        img("icons/__missing_demo__.svg")
            .size_full()
            .object_fit(fit_mode)
            .grayscale(state.grayscale)
            .with_fallback(move || {
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.))
                    .text_color(fallback_color)
                    .child("Fallback rendered")
                    .into_any_element()
            })
    } else {
        img(preview_image.clone())
            .size_full()
            .object_fit(fit_mode)
            .grayscale(state.grayscale)
            .with_fallback(move || {
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.))
                    .text_color(fallback_color)
                    .child("Unavailable")
                    .into_any_element()
            })
    };

    let interactive = full_panel(cx)
        .child(asset_controls)
        .child(fit_controls)
        .child(
            div()
                .w_full()
                .max_w(px(280.))
                .h(px(120.))
                .p(px(8.))
                .border_1()
                .border_color(colors.border)
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .child(preview_element),
        );

    let fit_cards = div()
        .w_full()
        .py(px(10.))
        .flex()
        .flex_wrap()
        .gap(px(10.))
        .children((0..4).map(|ix| {
            let (label, mode) = image_fit(ix);
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .items_center()
                .child(
                    div()
                        .w(px(84.))
                        .h(px(56.))
                        .border_1()
                        .border_color(colors.border)
                        .overflow_hidden()
                        .child(
                            img(preview_image.clone())
                                .size_full()
                                .object_fit(mode)
                                .grayscale(state.grayscale),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(colors.muted_foreground)
                        .child(label),
                )
        }));

    let embedded_fallback_color = colors.muted_foreground;
    let missing_fallback_color = colors.muted_foreground;
    let page = grid
        .page()
        .child(grid.section("Interactive", [], view, cx, [interactive]))
        .child(grid.section("Object fit", [], view, cx, [fit_cards]))
        .child(
            grid.section(
                "Sources",
                [],
                view,
                cx,
                [
                    grid.row(
                        "Asset path",
                        div()
                            .size(px(48.))
                            .border_1()
                            .border_color(colors.border)
                            .p(px(4.))
                            .child(
                                img(asset_symbol.path())
                                    .size_full()
                                    .object_fit(ObjectFit::Contain)
                                    .with_fallback(move || {
                                        div()
                                            .size_full()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(px(10.))
                                            .text_color(embedded_fallback_color)
                                            .child("N/A")
                                            .into_any_element()
                                    }),
                            ),
                    ),
                    grid.row(
                        "Grayscale",
                        div()
                            .size(px(48.))
                            .border_1()
                            .border_color(colors.border)
                            .p(px(4.))
                            .child(
                                img(preview_image)
                                    .size_full()
                                    .object_fit(ObjectFit::Contain)
                                    .grayscale(true),
                            ),
                    ),
                    grid.row(
                        "Fallback",
                        div()
                            .w(px(120.))
                            .h(px(40.))
                            .border_1()
                            .border_color(colors.border)
                            .child(img("icons/__missing_demo__.svg").size_full().with_fallback(
                                move || {
                                    div()
                                        .size_full()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(11.))
                                        .text_color(missing_fallback_color)
                                        .child("Missing asset")
                                        .into_any_element()
                                },
                            )),
                    ),
                ],
            ),
        );

    let mode = if state.force_fallback {
        "Fallback"
    } else if state.grayscale {
        "Grayscale"
    } else {
        "Color"
    };
    (format!("{asset_name}  ·  {fit_name}  ·  {mode}"), page)
}

// ---------------------------------------------------------------------------
// 11. Marker
// ---------------------------------------------------------------------------

struct MarkerState {
    loading: bool,
    shimmer: bool,
    alignment: usize,
    retries: usize,
}

impl Default for MarkerState {
    fn default() -> Self {
        Self {
            loading: true,
            shimmer: false,
            alignment: 0,
            retries: 0,
        }
    }
}

fn render_marker(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let colors = theme_colors(cx);
    let state = &view.content.marker;
    let alignments = [
        ("Start", MarkerAlignment::Start),
        ("Center", MarkerAlignment::Center),
        ("End", MarkerAlignment::End),
    ];
    let (align_name, align_value) = alignments[state.alignment % alignments.len()];
    let loading_style = if state.shimmer {
        MarkerLoadingStyle::Shimmer
    } else {
        MarkerLoadingStyle::Spinner
    };

    let variants = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .py(px(10.))
        .child(Marker::new().content(MarkerContent::new().text("Plain status update")))
        .child(
            Marker::new()
                .with_variant(MarkerVariant::Separator)
                .content(MarkerContent::new().text("Earlier messages")),
        )
        .child(
            Marker::new()
                .with_variant(MarkerVariant::Border)
                .content(MarkerContent::new().text("Unread messages")),
        );

    let aligned = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .py(px(10.))
        .child(
            Marker::new()
                .alignment(MarkerAlignment::Start)
                .content(MarkerContent::new().text("Start aligned")),
        )
        .child(
            Marker::new()
                .alignment(MarkerAlignment::Center)
                .icon(MarkerIcon::new().child(Icon::new(Symbol::Info)))
                .content(MarkerContent::new().text("End-to-end encrypted")),
        )
        .child(
            Marker::new()
                .alignment(MarkerAlignment::End)
                .content(MarkerContent::new().text("Delivered")),
        )
        .child(
            Marker::new()
                .with_variant(MarkerVariant::Separator)
                .alignment(MarkerAlignment::End)
                .content(MarkerContent::new().text("Today")),
        );

    let status_rows = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .py(px(10.))
        .child(
            Marker::new()
                .icon(MarkerIcon::new().child(Icon::new(Symbol::CircleCheck)))
                .content(MarkerContent::new().text("Online")),
        )
        .child(
            Marker::new()
                .icon(MarkerIcon::new().child(Spinner::new().xsmall()))
                .content(MarkerContent::new().text("Typing…")),
        )
        .child(
            Marker::new()
                .icon(MarkerIcon::new().child(Icon::new(Symbol::Bell)))
                .content(MarkerContent::new().text("Unread notice")),
        )
        .child(
            Marker::new()
                .alignment(MarkerAlignment::Center)
                .text_color(colors.destructive)
                .icon(MarkerIcon::new().child(Icon::new(Symbol::Info)))
                .content(MarkerContent::new().text(if state.retries == 0 {
                    "Message could not be sent."
                } else {
                    "Retry queued."
                }))
                .child(
                    Button::new("marker-retry-btn")
                        .text()
                        .small()
                        .label(if state.retries == 0 {
                            "Retry".to_owned()
                        } else {
                            format!("Retry ({})", state.retries)
                        })
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.content.marker.retries += 1;
                            cx.notify();
                        })),
                ),
        );

    let loading_controls = control_bar()
        .child(
            Button::new("marker-loading-toggle")
                .outline()
                .small()
                .selected(state.loading)
                .label(if state.loading {
                    "Loading: On"
                } else {
                    "Loading: Off"
                })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.marker.loading = !view.content.marker.loading;
                    cx.notify();
                })),
        )
        .child(
            Button::new("marker-style-toggle")
                .outline()
                .small()
                .selected(state.shimmer)
                .label(if state.shimmer {
                    "Style: Shimmer"
                } else {
                    "Style: Spinner"
                })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.marker.shimmer = !view.content.marker.shimmer;
                    cx.notify();
                })),
        )
        .child(
            Button::new("marker-align-cycle")
                .outline()
                .small()
                .label(format!("Align: {align_name}"))
                .on_click(cx.listener(|view, _, _, cx| {
                    view.content.marker.alignment = (view.content.marker.alignment + 1) % 3;
                    cx.notify();
                })),
        );

    // saseon names a loading marker's spinner and shimmer by position inside
    // the marker, so loading markers that share a parent need ids of their own.
    let loading_panel = full_panel(cx)
        .child(loading_controls)
        .child(
            Marker::new()
                .id("marker-live")
                .loading(state.loading)
                .with_loading_style(loading_style)
                .alignment(align_value)
                .content(MarkerContent::new().text(if state.loading {
                    if state.shimmer {
                        "Thinking through response"
                    } else {
                        "Loading history…"
                    }
                } else {
                    "Up to date"
                })),
        )
        .child(
            Marker::new()
                .id("marker-spinner")
                .loading(true)
                .with_loading_style(MarkerLoadingStyle::Spinner)
                .content(MarkerContent::new().text("Spinner loading")),
        )
        .child(
            Marker::new()
                .id("marker-shimmer")
                .loading(true)
                .with_loading_style(MarkerLoadingStyle::Shimmer)
                .content(MarkerContent::new().text("Shimmer loading")),
        );

    let page = grid
        .page()
        .child(grid.section("Variants", [], view, cx, [variants]))
        .child(grid.section("Alignment", [], view, cx, [aligned]))
        .child(grid.section("Status", [], view, cx, [status_rows]))
        .child(grid.section("Loading", [], view, cx, [loading_panel]));

    let style = if state.shimmer { "Shimmer" } else { "Spinner" };
    let loading = if state.loading { "on" } else { "off" };
    let status = format!(
        "Loading: {loading} ({style})  ·  Retries: {}",
        state.retries
    );
    (status, page)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tint_svg_replaces_black_and_current_color() {
        let sample = br##"<svg stroke="currentColor"><path stroke="#000"/></svg>"##;
        let tinted = String::from_utf8(tint_svg(sample, "#123456")).unwrap();
        assert_eq!(
            tinted,
            r##"<svg stroke="#123456"><path stroke="#123456"/></svg>"##
        );
    }

    #[test]
    fn task_toggle_updates_only_marker_range() {
        let source = "- [ ] First\n- [x] Second";
        let toggled = apply_task_toggle(source, 2..5, true).unwrap();
        assert_eq!(toggled, "- [x] First\n- [x] Second");
        let untoggled = apply_task_toggle(&toggled, 14..17, false).unwrap();
        assert_eq!(untoggled, "- [x] First\n- [ ] Second");
        assert!(apply_task_toggle(source, 0..999, true).is_none());
    }

    #[test]
    fn built_in_assets_load_for_all_demo_icons() {
        for (_, sym) in ICON_CATALOG {
            let bytes = AllAssets.load(sym.path().as_ref()).unwrap();
            assert!(bytes.is_some(), "missing built-in asset for {:?}", sym);
        }
        for (_, sym) in IMAGE_ASSETS {
            let bytes = AllAssets.load(sym.path().as_ref()).unwrap();
            assert!(
                bytes.is_some(),
                "missing built-in image asset for {:?}",
                sym
            );
        }
    }
}
