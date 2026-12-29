//! The examples of [`ProgressCircle`].

use saseon::progress_circle::ProgressCircle;
use saseon::theme::Tone;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _};
use saseon::{Sizable as _, component::Size};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["progress-circle", "loading"];

/// The keys the page lists: none, as a progress takes no focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "loading" => loading().into_any_element(),
        _ => progress_circle().into_any_element(),
    }
}

fn progress_circle() -> impl IntoElement {
    row()
        .child(ProgressCircle::new("queued").accessibility_label("Queued"))
        .child(
            ProgressCircle::new("upload")
                .value(40.)
                .accessibility_label("Upload"),
        )
        .child(
            ProgressCircle::new("sync")
                .value(75.)
                .color(Tone::Success)
                .accessibility_label("Sync")
                .value_text("3 of 4 files")
                .with_size(Size::Large),
        )
}

fn loading() -> impl IntoElement {
    row()
        .child(
            ProgressCircle::new("waiting")
                .loading(true)
                .accessibility_label("Waiting"),
        )
        .child(
            ProgressCircle::new("waiting-small")
                .loading(true)
                .accessibility_label("Waiting for the server")
                .with_size(Size::Small),
        )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{line, open, reaches_nothing};

    #[saseon::test]
    fn a_ring_is_read_with_its_value(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::ProgressCircle, "progress-circle");
        assert!(line(&mut window, "Upload").contains("40"));
        assert!(reaches_nothing(&mut window));
    }
}
