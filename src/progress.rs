//! How far something under way has come: a download, an update, a copy.

use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px, relative,
};

use gpui_base::{self as base, StyledExt as _};

use crate::draw::{Cut, hatch};
use crate::theme::sized;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

/// The height of the bar at `size`: the draft's 6px at Medium.
fn height(size: Size) -> f32 {
    match size {
        Size::XSmall => 2.,
        Size::Small => 4.,
        Size::Large => 8.,
        Size::Medium => 6.,
        // A size given in pixels is the bar's height, as GPUI Kit's.
        Size::Size(height) => f32::from(height),
    }
}

/// A bar as wide as its parent: what is done filled in ink (or a tone), what is not yet hatched, as the line language
/// draws what is not yet one's own. Cut into equal cells when it counts steps, such as files. [`Self::loading`], it is
/// under way with no knowing how far: hatched whole. It is the behaviour layer's `Progress`, a progress indicator to
/// assistive technology, with its value as a percentage from 0 to 100 or the words the app gives.
///
/// It is [`Sizable`], as GPUI Kit's bar is: 2, 4, 6 (the default, the draft's) and 8px high.
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    name: SharedString,
    value: f32,
    loading: bool,
    segments: usize,
    color: crate::theme::Color,
    value_text: Option<SharedString>,
    size: Size,
    style: gpui::StyleRefinement,
}

impl Progress {
    /// An empty bar with a stable id, as GPUI Kit's. Name it with [`Self::accessibility_label`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: SharedString::default(),
            value: 0.,
            loading: false,
            segments: 1,
            color: Tone::Ink.into(),
            value_text: None,
            size: Size::Medium,
            style: gpui::StyleRefinement::default(),
        }
    }

    /// What assistive technology names it: what is under way ("Copy", "Upload").
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// How far it has come, from 0 to 100, as GPUI Kit's.
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0., 100.);
        self
    }

    /// Under way with no knowing how far, hatched whole, as GPUI Kit's `loading`.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Cut the bar into `segments` equal cells, one for each step it counts.
    #[must_use]
    pub fn segments(mut self, segments: usize) -> Self {
        self.segments = segments.max(1);
        self
    }

    /// Fill what is done in `tone` instead of ink: a status, such as an error. GPUI Kit's `color`, which saseon takes
    /// from the theme.
    #[must_use]
    pub fn color(mut self, color: impl Into<crate::theme::Color>) -> Self {
        self.color = color.into();
        self
    }

    /// What assistive technology reads as the value, such as `3 of 8 files` or `42%`.
    #[must_use]
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }
}

impl gpui::Styled for Progress {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

/// The bar at four heights.
impl Sizable for Progress {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let selector = id.clone();
        let done = if self.loading { 0. } else { self.value / 100. };
        #[expect(
            clippy::cast_precision_loss,
            reason = "a bar is never cut into more cells than an f32 counts exactly"
        )]
        let cells = self.segments as f32;
        // The behaviour layer's progress: what assistive technology reads of it, the role, the name and the value from
        // 0 to 100, none while there is no knowing.
        base::Progress::new(id)
            .accessibility_label(self.name)
            .value((done * 10_000.).round() / 100.)
            .indeterminate(self.loading)
            .debug_selector(move || selector.to_string())
            .when_some(
                self.value_text,
                gpui::StatefulInteractiveElement::aria_value,
            )
            .relative()
            .w_full()
            .h(sized(self.size, height(self.size)))
            .flex_none()
            .refine_style(&self.style)
            .child(hatch(Cut::default(), theme.hair(), theme.panel()))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(relative(done))
                    .bg(self.color.resolve(&theme)),
            )
            // The gaps between the cells, in the panel, over both.
            .children((1..self.segments).map(|cell| {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "a bar is never cut into more cells than an f32 counts exactly"
                )]
                let at = cell as f32 / cells;
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(relative(at))
                    .w(unit(2.))
                    .ml(px(-1.))
                    .bg(theme.panel())
            }))
    }
}

/// The ring that fills, at the place GPUI Kit gives it.
pub use crate::progress_circle::ProgressCircle;

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .p(px(10.))
                .w(px(220.))
                .child(
                    Progress::new("download")
                        .accessibility_label("Download")
                        .value(42.)
                        .value_text("42%"),
                )
                .child(
                    Progress::new("files")
                        .accessibility_label("Files")
                        .value(37.5)
                        .segments(8)
                        .value_text("3 of 8 files"),
                )
                .child(
                    Progress::new("failed")
                        .accessibility_label("Failed")
                        .value(70.)
                        .color(Tone::Error),
                )
                .child(
                    Progress::new("waiting")
                        .accessibility_label("Waiting")
                        .loading(true),
                )
        }
    }

    #[gpui::test]
    fn the_bars_say_how_far_they_have_come(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["download", "files", "failed", "waiting"])
            )
        );
    }

    #[test]
    fn the_bars_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(220.), px(80.)), |_, cx| cx.new(|_| Probe));
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}

#[cfg(test)]
mod size_tests {
    use gpui::{
        AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
        div, px, size,
    };

    use super::Progress;
    use crate::assets::Assets;
    use crate::test::SceneTest;
    use crate::theme::{Scheme, Theme, ThemeMode};
    use crate::{Sizable as _, component::Size};

    /// The part at each size, from the smallest.
    struct Sizes;

    impl Render for Sizes {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .w(px(200.))
                .children(
                    [Size::XSmall, Size::Small, Size::Medium, Size::Large]
                        .into_iter()
                        .enumerate()
                        .map(|(at, size)| {
                            Progress::new(("size", at))
                                .accessibility_label("Copy")
                                .value(40.)
                                .with_size(size)
                        }),
                )
        }
    }

    #[test]
    fn each_size_in_the_light_look() {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        insta::assert_snapshot!(
            "sizes",
            scene.draw(size(px(216.), px(80.)), |_, cx| cx.new(|_| Sizes))
        );
    }
}
