//! A message in a conversation, as GPUI Kit composes it: [`Message`] holds a [`MessageAvatar`], a [`MessageHeader`], a
//! [`MessageContent`] (usually a [`Bubble`](crate::bubble::Bubble)) and a [`MessageFooter`], at the start or the end of
//! the line by its [`MessageAlignment`]; [`MessageGroup`] stacks messages. Drawn in the line language: the header and
//! footer muted at the label's step, the avatar on a square a step off the panel.

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, prelude::FluentBuilder as _,
};
use gpui_base::StyledExt as _;

use crate::bubble::Bubble;
use crate::styled::{RoleOverride, ThemeStyled as _};
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{h_flex, v_flex};

/// The gap between a message's parts, and between its content and its avatar's column.
const GAP: f32 = 10.;

/// The width of the avatar's column with its gap, which a footer is moved by to stand under the content.
const AVATAR_COLUMN: f32 = 40.;

/// Which end of the line a message stands at, as the writing runs: the start (another's) or the end (one's own).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageAlignment {
    /// At the start of the line.
    #[default]
    Start,
    /// At the end of the line.
    End,
}

impl MessageAlignment {
    /// Whether it stands at the right, the layout's direction taken into account.
    pub(crate) fn is_right(self, cx: &App) -> bool {
        (self == Self::End) != gpui_base::LayoutDirection::global(cx).is_rtl()
    }
}

/// Builders shared by the plain slots.
macro_rules! slot {
    ($name:ident) => {
        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }
    };
}

/// Messages one under another.
#[derive(IntoElement)]
pub struct MessageGroup {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl MessageGroup {
    /// An empty group.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

slot!(MessageGroup);

impl RenderOnce for MessageGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        v_flex()
            .min_w_0()
            .gap(unit(8.))
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// One message: its avatar beside its content, the header over and the footer under, all at the alignment's end.
#[derive(IntoElement)]
pub struct Message {
    id: Option<ElementId>,
    role: RoleOverride,
    style: StyleRefinement,
    stack_style: StyleRefinement,
    alignment: MessageAlignment,
    avatar: Option<MessageAvatar>,
    header: Option<MessageHeader>,
    content: Option<MessageContent>,
    footer: Option<MessageFooter>,
}

impl Message {
    /// An empty message at the start.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            role: RoleOverride::default(),
            style: StyleRefinement::default(),
            stack_style: StyleRefinement::default(),
            alignment: MessageAlignment::Start,
            avatar: None,
            header: None,
            content: None,
            footer: None,
        }
    }

    /// Which end of the line it stands at.
    #[must_use]
    pub fn alignment(mut self, alignment: MessageAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Its id, which a role needs.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The role a screen reader gives it (an article, a list item); it needs an [`Self::id`].
    #[must_use]
    pub fn role(mut self, role: impl Into<RoleOverride>) -> Self {
        self.role = role.into();
        self
    }

    /// A style for the column of the header and the content.
    #[must_use]
    pub fn with_stack_style(mut self, style: StyleRefinement) -> Self {
        self.stack_style = style;
        self
    }

    /// `avatar`, in a [`MessageAvatar`].
    #[must_use]
    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(MessageAvatar::new().child(avatar));
        self
    }

    /// The avatar's slot, as it is given.
    #[must_use]
    pub fn avatar_slot(mut self, avatar: MessageAvatar) -> Self {
        self.avatar = Some(avatar);
        self
    }

    /// The line over the content.
    #[must_use]
    pub fn header(mut self, header: MessageHeader) -> Self {
        self.header = Some(header);
        self
    }

    /// What the message says.
    #[must_use]
    pub fn content(mut self, content: MessageContent) -> Self {
        self.content = Some(content);
        self
    }

    /// The line under the content.
    #[must_use]
    pub fn footer(mut self, footer: MessageFooter) -> Self {
        self.footer = Some(footer);
        self
    }
}

impl Default for Message {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Message {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Message {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let alignment = self.alignment;
        let is_right = alignment.is_right(cx);
        let has_avatar = self.avatar.is_some();
        let ghost = self
            .content
            .as_ref()
            .is_some_and(|content| content.has_ghost_bubble);
        let row = v_flex()
            .relative()
            .w_full()
            .min_w_0()
            .gap(unit(GAP))
            .map(|this| {
                if is_right {
                    this.items_end()
                } else {
                    this.items_start()
                }
            })
            .refine_style(&self.style)
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .items_end()
                    .gap(unit(8.))
                    .when(is_right, gpui::Styled::flex_row_reverse)
                    .when_some(self.avatar, ParentElement::child)
                    .child(
                        v_flex()
                            .w_full()
                            .min_w_0()
                            .gap(unit(GAP))
                            .map(|this| {
                                if is_right {
                                    this.items_end()
                                } else {
                                    this.items_start()
                                }
                            })
                            .refine_style(&self.stack_style)
                            .when_some(self.header, |this, header| {
                                this.child(header.with_inherited_content_inset(!ghost))
                            })
                            .when_some(self.content, |this, content| {
                                this.child(content.aligned(alignment))
                            }),
                    ),
            )
            .when_some(self.footer, |this, footer| {
                this.child(
                    footer
                        .with_inherited_content_inset(!ghost)
                        .when(has_avatar && !is_right, |this| this.ml(unit(AVATAR_COLUMN)))
                        .when(has_avatar && is_right, |this| this.mr(unit(AVATAR_COLUMN))),
                )
            });
        match (self.id, self.role) {
            (Some(id), RoleOverride::Role(role)) => row.id(id).role(role).into_any_element(),
            (Some(id), _) => row.id(id).into_any_element(),
            (None, _) => row.into_any_element(),
        }
    }
}

/// The slot of a message's avatar: at least 32px, on a square a step off the panel, at the bottom of the message.
#[derive(IntoElement)]
pub struct MessageAvatar {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl MessageAvatar {
    /// An empty slot.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

slot!(MessageAvatar);

impl RenderOnce for MessageAvatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        h_flex()
            .relative()
            .min_w(unit(32.))
            .flex_none()
            .items_center()
            .justify_center()
            .self_end()
            .overflow_hidden()
            .fill(Fill::Panel2, cx.theme())
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// Builders and drawing shared by the header and the footer: a muted line at the label's step, inset as far as the
/// bubble's words unless the bubble has no surface.
macro_rules! edge_line {
    ($name:ident, $what:literal) => {
        #[doc = concat!("The line ", $what, " a message's content: muted, at the label's step.")]
        #[derive(IntoElement)]
        pub struct $name {
            style: StyleRefinement,
            content_inset: Option<bool>,
            children: Vec<AnyElement>,
        }

        impl $name {
            /// An empty line.
            #[must_use]
            pub fn new() -> Self {
                Self {
                    style: StyleRefinement::default(),
                    content_inset: None,
                    children: Vec::new(),
                }
            }

            /// Whether it is inset as far as the bubble's words; it is unless the bubble is a ghost.
            #[must_use]
            pub fn content_inset(mut self, content_inset: bool) -> Self {
                self.content_inset = Some(content_inset);
                self
            }

            fn with_inherited_content_inset(mut self, content_inset: bool) -> Self {
                self.content_inset.get_or_insert(content_inset);
                self
            }
        }

        slot!($name);

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                h_flex()
                    .max_w_full()
                    .min_w_0()
                    .gap(unit(4.))
                    .step(Step::Label)
                    .tone(Tone::Muted, cx.theme())
                    .when(self.content_inset.unwrap_or(true), |this| {
                        this.px(unit(12.))
                    })
                    .refine_style(&self.style)
                    .children(self.children)
            }
        }
    };
}

edge_line!(MessageHeader, "over");
edge_line!(MessageFooter, "under");

/// What a message says: bubbles, or anything, one under another at the message's end.
#[derive(IntoElement)]
pub struct MessageContent {
    style: StyleRefinement,
    alignment: MessageAlignment,
    has_ghost_bubble: bool,
    children: Vec<AnyElement>,
}

impl MessageContent {
    /// Empty content.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            alignment: MessageAlignment::Start,
            has_ghost_bubble: false,
            children: Vec::new(),
        }
    }

    /// Put `bubble` after what it has; a ghost bubble takes the inset off the header and the footer.
    #[must_use]
    pub fn bubble(mut self, bubble: Bubble) -> Self {
        self.has_ghost_bubble |= bubble.is_ghost();
        self.children.push(bubble.into_any_element());
        self
    }

    fn aligned(mut self, alignment: MessageAlignment) -> Self {
        self.alignment = alignment;
        self
    }
}

slot!(MessageContent);

impl RenderOnce for MessageContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_right = self.alignment.is_right(cx);
        v_flex()
            .w_full()
            .max_w_full()
            .min_w_0()
            .gap(unit(GAP))
            .map(|this| {
                if is_right {
                    this.items_end()
                } else {
                    this.items_start()
                }
            })
            .refine_style(&self.style)
            .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
        Window, div, px,
    };

    use super::{
        Message, MessageAlignment, MessageContent, MessageFooter, MessageGroup, MessageHeader,
    };
    use crate::bubble::{Bubble, BubbleReactions, BubbleVariant};
    use crate::marker::{Marker, MarkerContent, MarkerVariant};
    use crate::theme::ActiveTheme as _;

    /// A conversation: a day's separator, a message from another and one's own answer with a reaction, then a marker
    /// that something is still going on.
    struct Conversation;

    impl Render for Conversation {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p(px(8.)).bg(cx.theme().panel()).child(
                MessageGroup::new()
                    .child(
                        div().debug_selector(|| "separator".to_owned()).child(
                            Marker::new()
                                .with_variant(MarkerVariant::Separator)
                                .content(MarkerContent::new().text("Today")),
                        ),
                    )
                    .child(
                        Message::new()
                            .avatar(div().size(px(32.)).child("A"))
                            .header(MessageHeader::new().child("Ada"))
                            .content(
                                MessageContent::new().bubble(
                                    Bubble::new().with_variant(BubbleVariant::Secondary).child(
                                        div()
                                            .debug_selector(|| "theirs".to_owned())
                                            .child("Is the release out?"),
                                    ),
                                ),
                            ),
                    )
                    .child(
                        Message::new()
                            .alignment(MessageAlignment::End)
                            .content(
                                MessageContent::new().bubble(
                                    Bubble::new()
                                        .child(
                                            div()
                                                .debug_selector(|| "mine".to_owned())
                                                .child("This morning."),
                                        )
                                        .reactions(BubbleReactions::new().child("+1")),
                                ),
                            )
                            .footer(MessageFooter::new().child("Read")),
                    )
                    .child(
                        div().debug_selector(|| "writing".to_owned()).child(
                            Marker::new()
                                .loading(true)
                                .content(MarkerContent::new().text("Writing")),
                        ),
                    ),
            )
        }
    }

    crate::test::states!(
        |_: &mut Window, _: &mut Context<Conversation>| Conversation,
        (320., 260.),
        ["separator", "theirs", "mine", "writing"]
    );
}
