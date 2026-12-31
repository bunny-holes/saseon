//! The examples of [`Attachment`].

use saseon::ActiveTheme as _;
use saseon::attachment::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentGroup, AttachmentMedia,
    AttachmentStatus, AttachmentTitle,
};
use saseon::{AnyElement, Axis, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["attachment", "cards"];

/// The keys the page lists, each with what it does by the name of its words; the test below presses each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Space Return", "press")];

/// A file's chip at `status`, which says it in its description.
fn chip(
    id: &'static str,
    name: &'static str,
    status: AttachmentStatus,
    words: &'static str,
) -> Attachment {
    Attachment::new()
        .id(id)
        .status(status)
        .media(
            AttachmentMedia::new()
                .child(name.rsplit('.').next().unwrap_or_default().to_uppercase()),
        )
        .content(
            AttachmentContent::new()
                .title(AttachmentTitle::new(name))
                .description(AttachmentDescription::new(words)),
        )
}

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    if example == "cards" {
        return AttachmentGroup::new("photos")
            .with_edge_fade(cx.theme().panel())
            .children(["harbour.png", "market.png", "station.png"].map(|name| {
                Attachment::new()
                    .axis(Axis::Vertical)
                    .media(AttachmentMedia::new().child("PNG"))
                    .content(AttachmentContent::new().title(AttachmentTitle::new(name)))
            }))
            .w_full()
            .max_w(px(420.))
            .into_any_element();
    }
    div()
        .w_full()
        .max_w(px(260.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            chip("report", "report.pdf", AttachmentStatus::Complete, "1.2 MB")
                .on_remove(|_, _, _| {}),
        )
        .child(chip("notes", "notes.txt", AttachmentStatus::Uploading, "4 KB").progress(60.))
        .child(
            chip("slides", "slides.key", AttachmentStatus::Failed, "Not sent")
                .on_retry(|_, _, _| {}),
        )
        .child(chip(
            "draft",
            "draft.md",
            AttachmentStatus::Pending,
            "Waiting",
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn tab_reaches_the_controls_and_return_presses(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Attachment, "attachment");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Remove").contains("focused"));
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Retry").contains("focused"));
    }
}
