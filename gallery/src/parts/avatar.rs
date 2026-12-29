//! The examples of [`Avatar`] and [`AvatarGroup`].

use saseon::avatar::{Avatar, AvatarGroup};
use saseon::{AnyElement, Context, IntoElement, ParentElement as _};
use saseon::{Sizable as _, component::Size};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["avatar", "group"];

/// The keys the page lists: none, as an avatar takes no focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "group" => group().into_any_element(),
        _ => avatar().into_any_element(),
    }
}

fn avatar() -> impl IntoElement {
    row()
        .child(Avatar::new().name("Ada Lovelace").with_size(Size::XSmall))
        .child(Avatar::new().name("Grace Hopper").with_size(Size::Small))
        .child(Avatar::new().name("Alan Turing"))
        .child(Avatar::new().name("Edsger Dijkstra").with_size(Size::Large))
        .child(Avatar::new())
}

fn group() -> impl IntoElement {
    row()
        .child(
            AvatarGroup::new()
                .children(
                    ["Ann Bell", "Cy Dunn", "Eve Fox", "Gus Hale", "Ivy Jones"]
                        .map(|name| Avatar::new().name(name)),
                )
                .limit(3),
        )
        .child(
            AvatarGroup::new()
                .children(["Kim Lee", "Mo Nash", "Oz Park"].map(|name| Avatar::new().name(name)))
                .limit(2)
                .ellipsis()
                .with_size(Size::Small),
        )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{line, open, reaches_nothing};

    #[saseon::test]
    fn an_avatar_is_read_by_its_name(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Avatar, "avatar");
        assert!(line(&mut window, "Ada Lovelace").contains("Image"));
        assert!(reaches_nothing(&mut window));
    }
}
