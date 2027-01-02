//! The examples of [`Carousel`].

use saseon::carousel::{
    Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPagination,
    CarouselPaginationItem, CarouselPrevious, CarouselState,
};
use saseon::{ActiveTheme as _, Sizable as _};
use saseon::{
    AnyElement, AppContext as _, Axis, Context, Entity, IntoElement, ParentElement as _,
    Styled as _, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["carousel", "vertical"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus"),
    ("Left Right", "next_slide"),
    ("Home End", "to_the_ends"),
];

/// The slides' words.
const SLIDES: [&str; 4] = ["Lines", "Corners", "Plates", "Rules"];

/// The carousel's state, made the first time it is drawn.
pub(super) fn prepare(example: &str, demo: &mut Demo, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let state: Entity<CarouselState> = if example == "vertical" {
        cx.new(|_| CarouselState::new(SLIDES.len()).with_axis(Axis::Vertical))
    } else {
        cx.new(|_| CarouselState::new(SLIDES.len()))
    };
    demo.held = Some(state.into_any());
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let theme = *cx.theme();
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<CarouselState>().ok())
    else {
        return div().into_any_element();
    };
    let content =
        SLIDES
            .iter()
            .enumerate()
            .fold(CarouselContent::new(&state), |content, (index, words)| {
                content.child(
                    CarouselItem::new(("slide", index), index, &state).child(
                        div()
                            .h(px(if example == "vertical" { 100. } else { 140. }))
                            .flex()
                            .items_center()
                            .justify_center()
                            .border_1()
                            .border_color(theme.hair())
                            .bg(theme.panel())
                            .text_color(theme.ink())
                            .child(*words),
                    ),
                )
            });
    let carousel = Carousel::new("carousel", &state);
    let carousel = if example == "vertical" {
        carousel
            .w(px(240.))
            .child(content.h(px(116.)))
            .child(CarouselPrevious::new(&state).small())
            .child(CarouselNext::new(&state).small())
    } else {
        carousel
            .w_full()
            .max_w(px(320.))
            .child(content)
            .child(CarouselPrevious::new(&state))
            .child(CarouselNext::new(&state))
            .child(
                CarouselPagination::new().children(
                    (0..SLIDES.len())
                        .map(|index| CarouselPaginationItem::new(("page", index), index, &state)),
                ),
            )
    };
    div()
        .w_full()
        .px(saseon::theme::unit(64.))
        .py(px(if example == "vertical" { 48. } else { 8. }))
        .child(carousel)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn the_keys_go_along_the_slides(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Carousel, "carousel");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Carousel").contains("focused"));
        window.update(|window, cx| window.press("right", cx));
        window.update(|window, cx| window.press("right", cx));
        window.update(|window, cx| window.press("left", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Go to slide 2").contains("selected=true"));
        window.update(|window, cx| window.press("end", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Go to slide 4").contains("selected=true"));
        window.update(|window, cx| window.press("home", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Go to slide 1").contains("selected=true"));
    }
}
