//! The examples of [`Message`], [`Bubble`] and [`Marker`].

use saseon::ActiveTheme as _;
use saseon::bubble::{Bubble, BubbleReactions, BubbleVariant};
use saseon::marker::{Marker, MarkerContent, MarkerLoadingStyle, MarkerVariant};
use saseon::message::{
    Message, MessageAlignment, MessageContent, MessageFooter, MessageGroup, MessageHeader,
};
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["message", "bubbles", "markers"];

/// The keys the page lists: none, as a message takes no focus; a control in it does.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    let body = match example {
        "bubbles" => bubbles().into_any_element(),
        "markers" => markers().into_any_element(),
        _ => conversation(cx).into_any_element(),
    };
    div()
        .w_full()
        .max_w(px(420.))
        .child(body)
        .into_any_element()
}

/// Another's question and one's own answer, under the day.
fn conversation(cx: &Context<Demo>) -> impl IntoElement {
    MessageGroup::new()
        .child(
            Marker::new()
                .with_variant(MarkerVariant::Separator)
                .content(MarkerContent::new().text("Today")),
        )
        .child(
            Message::new()
                .avatar(
                    div()
                        .size(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(cx.theme().muted())
                        .child("A"),
                )
                .header(MessageHeader::new().child("Ada").child("09:12"))
                .content(
                    MessageContent::new().bubble(
                        Bubble::new()
                            .with_variant(BubbleVariant::Secondary)
                            .child("Is the release out?"),
                    ),
                ),
        )
        .child(
            Message::new()
                .alignment(MessageAlignment::End)
                .content(
                    MessageContent::new().bubble(
                        Bubble::new()
                            .child("This morning, with the data table.")
                            .reactions(BubbleReactions::new().child("+1")),
                    ),
                )
                .footer(MessageFooter::new().child("Read")),
        )
}

/// Each surface a bubble has.
fn bubbles() -> impl IntoElement {
    MessageGroup::new().children(
        [
            (BubbleVariant::Filled, "Filled"),
            (BubbleVariant::Secondary, "Secondary"),
            (BubbleVariant::Tinted, "Tinted"),
            (BubbleVariant::Outline, "Outline"),
            (BubbleVariant::Ghost, "Ghost: the words alone"),
            (BubbleVariant::Destructive, "Not sent"),
        ]
        .map(|(variant, words)| Bubble::new().with_variant(variant).child(words)),
    )
}

/// A marker in each of its ways.
fn markers() -> impl IntoElement {
    MessageGroup::new()
        .child(Marker::new().content(MarkerContent::new().text("Edited")))
        .child(
            Marker::new()
                .with_variant(MarkerVariant::Separator)
                .content(MarkerContent::new().text("Yesterday")),
        )
        .child(
            Marker::new()
                .with_variant(MarkerVariant::Border)
                .content(MarkerContent::new().text("Earlier")),
        )
        .child(
            Marker::new()
                .loading(true)
                .content(MarkerContent::new().text("Writing")),
        )
        .child(
            Marker::new()
                .loading(true)
                .with_loading_style(MarkerLoadingStyle::Shimmer)
                .content(MarkerContent::new().text("Thinking")),
        )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_message_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Message, "message");
        assert!(reaches_nothing(&mut window));
    }
}
