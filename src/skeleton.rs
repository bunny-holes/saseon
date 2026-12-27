//! The place of something still coming, held at its size so nothing moves when it comes.

use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _,
};

use crate::a11y::static_text;
use crate::draw::{Cut, hatch, plate};
use crate::styled::StyledExt as _;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Tone};

/// The place of something still coming, such as a picture being fetched or a card of a page being read: a box on the
/// panel crossed by faint hatch lines, cut as what it stands for, with its words in the middle if it has any. It fills
/// the box its parent gives it, so the app sizes it as the thing it stands for and the thing takes its place without a
/// move. Assistive technology reads it as an image named by [`Self::accessibility_label`]. [`Self::still`] leaves the
/// hatch out, for a place that stays empty, such as a picture that will not come.
///
/// As GPUI Kit's, `Skeleton::new()` takes nothing; a named one takes an [`Self::id`] too where there are several.
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    name: SharedString,
    words: Option<SharedString>,
    cut: Cut,
    still: bool,
    style: gpui::StyleRefinement,
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl Skeleton {
    /// A place, as GPUI Kit's `Skeleton::new()`. Named with [`Self::accessibility_label`] it is read as an image;
    /// without a name it is a picture assistive technology passes by, as Kit's is.
    pub fn new() -> Self {
        Self {
            id: ElementId::Name("skeleton".into()),
            name: SharedString::default(),
            words: None,
            cut: Cut::default(),
            still: false,
            style: gpui::StyleRefinement::default(),
        }
    }
    /// A stable id, which a named place among others needs to keep apart from them.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The name assistive technology says for the place: what is coming ("Loading", "No picture").
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// Shows `words` in the middle, in the muted small step.
    #[must_use]
    pub fn words(mut self, words: impl Into<SharedString>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// Cuts the box as what it stands for is cut.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = cut;
        self
    }

    /// Leaves the hatch out: nothing is coming.
    #[must_use]
    pub fn still(mut self) -> Self {
        self.still = true;
        self
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for Skeleton {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let named = !self.name.is_empty();
        let theme = *cx.theme();
        let id = self.id;
        let selector = id.clone();
        div()
            .id(id.clone())
            .debug_selector(move || selector.to_string())
            .when(named, |place| place.role(Role::Image).aria_label(self.name))
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .refine_style(&self.style)
            .map(|place| {
                if self.still {
                    place.child(plate(self.cut, Some(theme.panel()), None))
                } else {
                    place.child(hatch(self.cut, theme.faint(), theme.panel()))
                }
            })
            .when_some(self.words, |place, words| {
                place.child(static_text(
                    ElementId::Name(format!("{id}-words").into()),
                    words.clone(),
                    div()
                        .relative()
                        .px(gpui::px(6.))
                        .step(Step::Small)
                        .tone(Tone::Muted, &theme)
                        .bg(theme.panel())
                        .child(words),
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext, px, size};

    use super::*;
    use crate::assets::Assets;
    use crate::draw::{Chamfer, cut};
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// A card's picture coming, a list's card coming, and a picture that will not come, each in a box of its own size.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap(px(8.))
                .p(px(8.))
                .child(
                    div().w(px(96.)).h(px(54.)).child(
                        Skeleton::new()
                            .id("coming")
                            .accessibility_label("Loading")
                            .words("Loading"),
                    ),
                )
                .child(
                    div().w(px(60.)).h(px(54.)).child(
                        Skeleton::new()
                            .id("card")
                            .accessibility_label("Loading")
                            .cut(cut(Chamfer::Row)),
                    ),
                )
                .child(
                    div().w(px(96.)).h(px(54.)).child(
                        Skeleton::new()
                            .id("none")
                            .accessibility_label("No picture")
                            .words("None")
                            .still(),
                    ),
                )
        }
    }

    #[gpui::test]
    fn a_placeholder_fills_its_box_and_is_read_by_its_name(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["coming", "card", "none"])
            )
        );
    }

    #[test]
    fn placeholders_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(290.), px(70.)), |_, cx| cx.new(|_| Probe))
            );
        }
    }

    /// A skeleton given no name: a picture assistive technology passes by, as GPUI Kit's.
    struct Unnamed;

    impl Render for Unnamed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size(gpui::px(40.)).child(Skeleton::new())
        }
    }

    #[gpui::test]
    fn a_skeleton_without_a_name_is_passed_by(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, mut window) = crate::test::open(cx, |_, _| Unnamed);
        window.run_until_parked();
        let tree = crate::test::a11y_tree(&mut window);
        assert!(!tree.contains("Image"), "{tree}");
    }
}
