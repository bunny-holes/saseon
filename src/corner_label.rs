//! A short label laid over a corner of a picture: its length, its state, a mark that it was seen.

use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, svg,
};

use crate::a11y::static_text;
use crate::draw::Corner;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill};

/// A short label laid over a corner of a picture: words, an icon, or both, on the veil (the see-through dark made for
/// text on a picture) or on a fill of its own, all of one height. It sits `Near` in from its corner of the nearest
/// positioned box (give the picture `relative()`), takes no room in the picture's layout, and sets its figures at one
/// width, so a length or a count keeps its size as it changes. Assistive technology reads it as text: its words, or its
/// name when it shows only an icon.
///
/// It is saseon's own: GPUI Kit has no label for a picture's corner. Its [`crate::badge::Badge`] is a count or a dot
/// laid on another element, and its [`crate::tag::Tag`] a label that stands in a line. It has one size, the draft's.
#[derive(IntoElement)]
pub struct CornerLabel {
    id: ElementId,
    name: SharedString,
    words: Option<SharedString>,
    icon: Option<SharedString>,
    fill: Fill,
    corner: Corner,
}

/// The side of a corner label's icon.
const ICON: f32 = 12.;
/// The height of every corner label: a line of the label step (16) and a `Hair` above and below.
const HEIGHT: f32 = 20.;

impl CornerLabel {
    /// A corner label showing `words`, read as them, on the veil in the top left corner.
    pub fn new(id: impl Into<ElementId>, words: impl Into<SharedString>) -> Self {
        let words = words.into();
        Self {
            id: id.into(),
            name: words.clone(),
            words: Some(words),
            icon: None,
            fill: Fill::Veil,
            corner: Corner::TopLeft,
        }
    }

    /// A corner label showing only `icon`, read as `name`.
    pub fn icon_only(
        id: impl Into<ElementId>,
        icon: impl Into<crate::icon::Icon>,
        name: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            words: None,
            icon: Some(crate::icon::glyph(icon)),
            fill: Fill::Veil,
            corner: Corner::TopLeft,
        }
    }

    /// Shows `icon` before the words.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// Reads the corner label as `name` in place of its words.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// Lays the corner label on `fill`, its text in the fill's own ink, in place of the veil.
    #[must_use]
    pub fn fill(mut self, fill: Fill) -> Self {
        self.fill = fill;
        self
    }

    /// Puts the corner label in `corner`.
    #[must_use]
    pub fn corner(mut self, corner: Corner) -> Self {
        self.corner = corner;
        self
    }
}

impl RenderOnce for CornerLabel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (_, ink) = theme.fill(self.fill);
        let inset = px(Space::Near.px());
        let label = div()
            .flex()
            .items_center()
            .h(unit(HEIGHT))
            .gap_by(Space::Tight)
            .pad_x(Space::Tight)
            .fill(self.fill, &theme)
            .step(Step::Label)
            .tabular()
            .when_some(self.icon, |label, icon| {
                label.child(svg().path(icon).size(unit(ICON)).text_color(ink))
            })
            .when_some(self.words, ParentElement::child);
        let placed =
            div()
                .debug_selector(|| self.id.to_string())
                .absolute()
                .map(|badge| match self.corner {
                    Corner::TopLeft => badge.top(inset).left(inset),
                    Corner::TopRight => badge.top(inset).right(inset),
                    Corner::BottomLeft => badge.bottom(inset).left(inset),
                    Corner::BottomRight => badge.bottom(inset).right(inset),
                });
        placed.child(static_text(self.id, self.name, label))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::assets::Assets;
    use crate::icon::IconName;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// A picture with a corner label in each corner: a state on a fill of its own, a seen mark, a length and a count.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div().p(px(8.)).child(
                div()
                    .relative()
                    .w(px(240.))
                    .h(px(135.))
                    .bg(theme.panel2())
                    .child(CornerLabel::new("state", "Waiting").fill(Fill::Warning))
                    .child(
                        CornerLabel::icon_only("seen", IconName::Check, "Seen")
                            .corner(Corner::TopRight),
                    )
                    .child(CornerLabel::new("length", "12:34").corner(Corner::BottomRight))
                    .child(
                        CornerLabel::new("count", "3")
                            .icon(IconName::Folder)
                            .accessibility_label("In three folders")
                            .corner(Corner::BottomLeft),
                    ),
            )
        }
    }

    #[gpui::test]
    fn a_badge_sits_in_its_corner_and_is_read_as_text(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["state", "seen", "length", "count"])
            )
        );
    }

    #[test]
    fn badges_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(256.), px(151.)), |_, cx| cx.new(|_| Probe))
            );
        }
    }
}
