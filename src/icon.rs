//! The icons of the line language: [`IconName`], each glyph by its name, and [`Icon`], a glyph drawn as a status with
//! its name, which a screen reader says and a tooltip shows. A control draws its own icon from an [`IconNamed`] (a
//! button's, a tag's): one of saseon's `IconName`s, or an app's own glyph, an enum of its own that implements the trait
//! with the path of an SVG its asset source holds, given to saseon's behind it with `Assets::with`. `Icon` is for a glyph
//! that stands alone. The glyphs are compiled into [`Assets`](crate::assets::Assets), from `saseon-assets`.

use std::sync::Arc;

use gpui::{
    App, ElementId, Image, ImageFormat, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, img,
    prelude::FluentBuilder as _, px, svg,
};

use crate::theme::ActiveTheme as _;
use crate::tooltip;
use crate::{Sizable, component::Size};

pub use saseon_assets::{IconName, IconNamed};

/// A glyph that stands alone as a status, 20px unless sized, in the muted ink: not interactive, read by the name
/// [`Self::accessibility_label`] gives it, which a tooltip shows under the pointer.
///
/// GPUI Kit's `Icon::new(icon)` takes no id: Kit's is a glyph alone. saseon's is in the accessibility tree and keeps a
/// tooltip, which GPUI gives only an element with an id, so it takes its id in `new`, as Kit's parts with state do. It
/// is [`Sizable`], as Kit's is: 12, 16, 20 (the default) and 24px.
#[derive(Clone, IntoElement)]
pub struct Icon {
    id: ElementId,
    glyph: SharedString,
    data: Option<Arc<[u8]>>,
    name: SharedString,
    size: Size,
}

/// An icon with no glyph yet, for [`Icon::path`] or [`Icon::data`] to give it one, as GPUI Kit's `Icon::default()`.
impl Default for Icon {
    fn default() -> Self {
        Self::new("icon", SharedString::default())
    }
}

/// A glyph by its name, its id its path, as GPUI Kit's `Icon` is made from an `IconName`.
impl<T: IconNamed> From<T> for Icon {
    fn from(icon: T) -> Self {
        let glyph = icon.path();
        Self::new(ElementId::Name(glyph.clone()), glyph)
    }
}

impl Icon {
    /// `icon`, with a stable id that keeps its tooltip apart from others': one of saseon's [`IconName`]s or an app's
    /// own [`IconNamed`] glyph, which its asset source holds (`Assets::with`).
    pub fn new(id: impl Into<ElementId>, icon: impl IconNamed) -> Self {
        Self {
            id: id.into(),
            glyph: icon.path(),
            data: None,
            name: SharedString::default(),
            size: Size::Medium,
        }
    }

    /// Draws the SVG at `path` in the app's asset source in place of the glyph it was given, as GPUI Kit's
    /// `Icon::path` does.
    #[must_use]
    pub fn path(mut self, path: impl Into<SharedString>) -> Self {
        self.glyph = path.into();
        self.data = None;
        self
    }

    /// Draws the SVG `data` in place of the glyph it was given, as GPUI Kit's `Icon::data` does: a picture in its own
    /// colours, not tinted.
    #[must_use]
    pub fn data(mut self, data: &[u8]) -> Self {
        self.data = Some(Arc::from(data));
        self
    }

    /// The SVG it draws: its own bytes, or the path of the glyph in the app's asset source.
    pub(crate) fn source(&self) -> Result<&[u8], &SharedString> {
        self.data.as_deref().ok_or(&self.glyph)
    }

    /// Whether it has a name to be read by.
    pub(crate) fn is_named(&self) -> bool {
        !self.name.is_empty()
    }

    /// The name assistive technology says and the tooltip shows: the state the glyph stands for.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }
}

/// The side of the glyph at `size`.
const fn side(size: Size) -> f32 {
    match size {
        Size::XSmall => 12.,
        Size::Small => 16.,
        Size::Large => 24.,
        Size::Medium | Size::Size(_) => 20.,
    }
}

/// The glyph at four sizes.
impl Sizable for Icon {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        debug_assert!(
            !self.name.is_empty(),
            "an icon that stands alone is read by its accessibility_label"
        );
        let host = div()
            .id(self.id.clone())
            .role(Role::Image)
            .aria_label(self.name.clone())
            .size(px(side(self.size)))
            .flex_none()
            .text_color(cx.theme().muted())
            // GPUI draws an icon only in the colour set on the icon itself.
            .map(|host| match self.data {
                Some(data) => host.child(
                    img(Arc::new(Image::from_bytes(ImageFormat::Svg, data.to_vec()))).size_full(),
                ),
                None => host.child(
                    svg()
                        .size_full()
                        .path(self.glyph)
                        .text_color(cx.theme().muted()),
                ),
            });
        #[cfg(feature = "test-support")]
        let host = crate::test::ControlTrace::watch(host, self.id.to_string(), None, cx);
        tooltip::with_tooltip(
            host,
            self.id,
            self.name,
            tooltip::Placement::Bottom,
            false,
            window,
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// An icon given no name: an image assistive technology cannot read, so a debug build stops at it.
    struct Unnamed;

    impl Render for Unnamed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(Icon::new("unnamed", IconName::Pulse))
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(expected = "an icon that stands alone is read by its accessibility_label")]
    fn an_icon_without_its_name_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| Unnamed);
        window.run_until_parked();
    }
}

#[cfg(test)]
mod size_tests {
    use gpui::{
        AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
        div, px, size,
    };

    use super::{Icon, IconName};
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
                .w(px(40.))
                .children(
                    [Size::XSmall, Size::Small, Size::Medium, Size::Large]
                        .into_iter()
                        .enumerate()
                        .map(|(at, size)| {
                            Icon::new(("size", at), IconName::Check)
                                .accessibility_label("Done")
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
            scene.draw(size(px(56.), px(120.)), |_, cx| cx.new(|_| Sizes))
        );
    }
}
