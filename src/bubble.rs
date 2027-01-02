//! A chat bubble, as GPUI Kit's: [`Bubble`] lays out its [`BubbleContent`], the surface, at most four fifths of the line
//! wide, with [`BubbleReactions`] on its edge; [`BubbleGroup`] stacks one sender's bubbles. Its surfaces are the line
//! language's fills, square as its boxes are: the accent for one's own words ([`BubbleVariant::Filled`]), a step off
//! the panel, the selection's tint, the panel with a hair, none, or the error's line.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};
use gpui_base::StyledExt as _;

use crate::button::Button;
use crate::message::MessageAlignment;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::v_flex;

/// The surface of a bubble.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleVariant {
    /// The accent, for one's own words.
    #[default]
    Filled,
    /// A step off the panel, in the muted ink's place the ink.
    Secondary,
    /// A step off the panel.
    Muted,
    /// The selection's tint.
    Tinted,
    /// The panel, edged with a hair.
    Outline,
    /// No surface, room or edge: the words alone.
    Ghost,
    /// The panel edged with the error's line, its words in the error's colour: what failed.
    Destructive,
}

/// The edge of a bubble its reactions sit on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleReactionSide {
    /// Over the bubble's top edge.
    Top,
    /// Under the bubble's bottom edge.
    #[default]
    Bottom,
}

/// A bubble: where it stands on the line, how wide, and its reactions; what it says goes in its [`BubbleContent`], and
/// children given to it go there too.
#[derive(IntoElement)]
pub struct Bubble {
    style: StyleRefinement,
    alignment: Option<MessageAlignment>,
    variant: BubbleVariant,
    content: BubbleContent,
    reactions: Option<BubbleReactions>,
}

impl Bubble {
    /// A filled bubble that takes its place from the message it is in.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            alignment: None,
            variant: BubbleVariant::Filled,
            content: BubbleContent::new(),
            reactions: None,
        }
    }

    /// Which end of the line it stands at.
    #[must_use]
    pub fn alignment(mut self, alignment: MessageAlignment) -> Self {
        self.alignment = Some(alignment);
        self
    }

    /// Its surface.
    #[must_use]
    pub fn with_variant(mut self, variant: BubbleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub(crate) fn is_ghost(&self) -> bool {
        self.variant == BubbleVariant::Ghost
    }

    /// Its surface, given whole; children already given to the bubble come first in it.
    #[must_use]
    pub fn content(mut self, mut content: BubbleContent) -> Self {
        let mut children = std::mem::take(&mut self.content.children);
        children.append(&mut content.children);
        content.children = children;
        self.content = content;
        self
    }

    /// The reactions on its edge.
    #[must_use]
    pub fn reactions(mut self, reactions: BubbleReactions) -> Self {
        self.reactions = Some(reactions);
        self
    }
}

impl Default for Bubble {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Bubble {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.children.extend(elements);
    }
}

impl Styled for Bubble {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Bubble {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let variant = self.variant;
        let mut content = self.content;
        content.variant = variant;
        content.alignment = self.alignment;
        div()
            .relative()
            .flex()
            .min_w_0()
            .flex_col()
            .flex_none()
            .gap(unit(4.))
            .max_w(relative(0.8))
            .when(variant == BubbleVariant::Ghost, |this| {
                this.w_full().max_w_full()
            })
            .when_some(self.alignment, |this, alignment| {
                if alignment.is_right(cx) {
                    this.self_end().ml_auto()
                } else {
                    this.self_start().mr_auto()
                }
            })
            .refine_style(&self.style)
            .child(content)
            .when_some(self.reactions, ParentElement::child)
    }
}

/// The surface of a [`Bubble`]: its room, its edge, its fill and its words' step.
#[derive(IntoElement)]
pub struct BubbleContent {
    style: StyleRefinement,
    variant: BubbleVariant,
    alignment: Option<MessageAlignment>,
    children: Vec<AnyElement>,
}

impl BubbleContent {
    /// An empty surface.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            variant: BubbleVariant::default(),
            alignment: None,
            children: Vec::new(),
        }
    }
}

impl Default for BubbleContent {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for BubbleContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for BubbleContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for BubbleContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let ghost = self.variant == BubbleVariant::Ghost;
        div()
            .min_w_0()
            .max_w_full()
            .when(!ghost, |this| {
                this.overflow_hidden()
                    .rounded(crate::draw::Radius::Plate)
                    .px(unit(12.))
                    .py(unit(8.))
            })
            .step(Step::Body)
            .when_some(self.alignment, |this, alignment| {
                if alignment.is_right(cx) {
                    this.self_end()
                } else {
                    this.self_start()
                }
            })
            .map(|this| match self.variant {
                BubbleVariant::Filled => this.fill(Fill::Accent, theme),
                BubbleVariant::Secondary | BubbleVariant::Muted => this.fill(Fill::Panel2, theme),
                BubbleVariant::Tinted => this.fill(Fill::Selection, theme),
                BubbleVariant::Outline => {
                    this.fill(Fill::Panel, theme)
                        .rule(Side::Around, Tone::Hair, theme)
                }
                BubbleVariant::Ghost => this.tone(Tone::Ink, theme),
                BubbleVariant::Destructive => this
                    .fill(Fill::Panel, theme)
                    .rule(Side::Around, Tone::Error, theme)
                    .tone(Tone::Error, theme),
            })
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// One sender's bubbles, one under another.
#[derive(IntoElement)]
pub struct BubbleGroup {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl BubbleGroup {
    /// An empty group.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Default for BubbleGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for BubbleGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for BubbleGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for BubbleGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        v_flex()
            .min_w_0()
            .gap(unit(8.))
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// What a reaction region holds: a button, which fills it edge to edge, or anything else.
enum BubbleReactionChild {
    Action(Box<Button>),
    Element(AnyElement),
}

/// Reactions on a bubble's edge: a strip a step off the panel, cut out of the panel round it, three quarters outside
/// the bubble. A reaction that acts is a [`Button`], given with [`Self::action`].
#[derive(IntoElement)]
pub struct BubbleReactions {
    style: StyleRefinement,
    side: BubbleReactionSide,
    alignment: MessageAlignment,
    children: Vec<BubbleReactionChild>,
}

impl BubbleReactions {
    /// Reactions under the bubble, at its end.
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            side: BubbleReactionSide::Bottom,
            alignment: MessageAlignment::End,
            children: Vec::new(),
        }
    }

    /// The edge they sit on.
    #[must_use]
    pub fn side(mut self, side: BubbleReactionSide) -> Self {
        self.side = side;
        self
    }

    /// Which end of the edge they sit at.
    #[must_use]
    pub fn alignment(mut self, alignment: MessageAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// A reaction that acts, as a button: the strip loses its room round it.
    #[must_use]
    pub fn action(mut self, action: Button) -> Self {
        self.children
            .push(BubbleReactionChild::Action(Box::new(action)));
        self
    }
}

impl Default for BubbleReactions {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for BubbleReactions {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children
            .extend(elements.into_iter().map(BubbleReactionChild::Element));
    }
}

impl Styled for BubbleReactions {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for BubbleReactions {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let has_action = self
            .children
            .iter()
            .any(|child| matches!(child, BubbleReactionChild::Action(_)));
        let children = self.children.into_iter().map(|child| match child {
            BubbleReactionChild::Action(action) => action.into_any_element(),
            BubbleReactionChild::Element(element) => element,
        });
        let is_right = self.alignment.is_right(cx);
        div()
            .absolute()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(unit(4.))
            .border(px(3.))
            .border_color(theme.panel())
            .fill(Fill::Panel2, theme)
            .step(Step::Body)
            .when(!has_action, |this| this.px(unit(6.)).py(unit(2.)))
            .map(|this| match self.side {
                BubbleReactionSide::Top => this.top(unit(-20.)),
                BubbleReactionSide::Bottom => this.bottom(unit(-20.)),
            })
            .map(|this| {
                if is_right {
                    this.right(unit(12.))
                } else {
                    this.left(unit(12.))
                }
            })
            .refine_style(&self.style)
            .children(children)
    }
}
