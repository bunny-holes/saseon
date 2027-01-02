//! A count, a dot or an icon laid on the corner of another element: how many wait in a folder, that something is new.

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px, svg,
};

use crate::a11y::static_text;
use crate::styled::ThemeStyled as _;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, mono};
use crate::{Sizable, component::Size};

/// What a badge shows.
#[derive(Clone, Default)]
enum Mark {
    /// Its count, hidden at zero.
    #[default]
    Number,
    /// A square dot.
    Dot,
    /// A glyph.
    Icon(SharedString),
}

/// GPUI Kit's `Badge` in saseon's lines: a count, a dot or an icon laid on the top right corner of the elements it
/// holds, filled with [`Fill::Error`] unless [`Self::color`] gives another fill. A count over [`Self::max`] shows the
/// max and a plus; a count of zero shows nothing. Its
/// figures keep one width as the count changes.
///
/// Assistive technology reads a count as its number, or as [`Self::accessibility_label`] when it has one, which says
/// what is counted ("3 unread"). A dot or an icon says nothing on its own, so it is read only by its label; one
/// without a label is a picture for the eye alone.
///
/// ```
/// use saseon::{IntoElement, ParentElement as _};
/// use saseon::badge::Badge;
/// use saseon::button::Button;
/// use saseon::icon::IconName;
///
/// # fn view() -> impl IntoElement {
/// Badge::new()
///     .count(3)
///     .accessibility_label("3 unread")
///     .child(Button::icon_only("inbox", IconName::Folder, "Inbox"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Badge {
    count: usize,
    max: usize,
    mark: Mark,
    fill: Fill,
    colors: Option<(gpui::Hsla, gpui::Hsla)>,
    size: Size,
    name: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl Default for Badge {
    fn default() -> Self {
        Self::new()
    }
}

impl Badge {
    /// A badge that counts, with nothing to count yet.
    pub fn new() -> Self {
        Self {
            count: 0,
            max: 99,
            mark: Mark::Number,
            fill: Fill::Error,
            colors: None,
            size: Size::Medium,
            name: None,
            children: Vec::new(),
        }
    }

    /// Shows a dot in place of a count.
    #[must_use]
    pub fn dot(mut self) -> Self {
        self.mark = Mark::Dot;
        self
    }

    /// Shows `count`; at zero the badge shows nothing.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    /// Shows `icon` in place of a count.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.mark = Mark::Icon(crate::icon::glyph(icon));
        self
    }

    /// The largest count shown: 99 until it is given. A larger one shows as `99+`.
    #[must_use]
    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    /// Fills the mark with `fill`, its figures in the fill's own ink.
    #[must_use]
    pub fn color(mut self, fill: Fill) -> Self {
        self.fill = fill;
        self.colors = None;
        self
    }

    /// A background and the contrasting ink supplied with it by an application palette.
    #[must_use]
    pub fn colors(mut self, background: gpui::Hsla, ink: gpui::Hsla) -> Self {
        self.colors = Some((background, ink));
        self
    }

    /// What assistive technology reads: what the count counts, or what the dot or the icon means.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }
}

impl ParentElement for Badge {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Sizable for Badge {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (back, ink) = self.colors.unwrap_or_else(|| theme.fill(self.fill));
        // The side of a count's or an icon's mark, and the size of its figures.
        let (side, figure) = match self.size {
            Size::Large => (20., 12.),
            Size::Small | Size::XSmall => (12., 8.),
            Size::Medium | Size::Size(_) => (16., 10.),
        };
        let shown = match &self.mark {
            Mark::Number => (self.count > 0).then(|| {
                let figures = if self.count > self.max {
                    format!("{}+", self.max)
                } else {
                    self.count.to_string()
                };
                let said = self.name.clone().unwrap_or_else(|| figures.clone().into());
                let mark = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(unit(side))
                    .min_w(unit(side))
                    .rounded_full()
                    .px(unit(4.))
                    .top(unit(-side / 2.))
                    .right(unit(-side / 2.))
                    .bg(back)
                    .text_color(ink)
                    .font_family(mono())
                    .text_size(unit(figure))
                    .line_height(unit(side))
                    .tabular()
                    .child(figures);
                (said, mark)
            }),
            Mark::Dot => Some((
                self.name.clone().unwrap_or_default(),
                div()
                    .size(unit(6.))
                    .rounded_full()
                    .top(px(0.))
                    .right(px(0.))
                    .bg(back),
            )),
            Mark::Icon(path) => Some((
                self.name.clone().unwrap_or_default(),
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(unit(side))
                    .bottom(px(0.))
                    .right(px(0.))
                    .rounded_full()
                    .bg(back)
                    .border_1()
                    .border_color(theme.ground())
                    .child(
                        svg()
                            .path(path.clone())
                            .size(unit(side - 6.))
                            .text_color(ink),
                    ),
            )),
        };
        div()
            .relative()
            .flex_none()
            .children(self.children)
            .when_some(shown, |host, (said, mark)| {
                let mark = mark.absolute().debug_selector(|| "badge".to_owned());
                if said.is_empty() {
                    host.child(mark)
                } else {
                    host.child(static_text(
                        ElementId::Name(format!("badge: {said}").into()),
                        said,
                        mark,
                    ))
                }
            })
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

    /// A box under each kind of badge, and a badge with nothing to count.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            let host = || div().size(px(32.)).bg(theme.panel2());
            div()
                .flex()
                .gap(px(24.))
                .p(px(16.))
                .child(
                    Badge::new()
                        .count(3)
                        .accessibility_label("3 unread")
                        .child(host()),
                )
                .child(Badge::new().count(120).child(host()))
                .child(
                    Badge::new()
                        .dot()
                        .color(Fill::Accent)
                        .accessibility_label("New")
                        .child(host()),
                )
                .child(
                    Badge::new()
                        .icon(IconName::Check)
                        .color(Fill::Success)
                        .with_size(Size::Large)
                        .accessibility_label("Kept")
                        .child(host()),
                )
                .child(Badge::new().count(0).child(host()))
                .child(Badge::new().count(7).with_size(Size::Small).child(host()))
        }
    }

    #[gpui::test]
    fn a_badge_lays_its_mark_on_the_corner_and_reads_what_it_counts(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["badge"])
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
                scene.draw(size(px(320.), px(72.)), |_, cx| cx.new(|_| Probe))
            );
        }
    }
}
