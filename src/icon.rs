//! The icons of the line language: [`IconName`], each glyph by its name, and [`Icon`], a glyph drawn as a status with
//! its name, which a screen reader says and a tooltip shows. A control draws its own icon from an [`IconNamed`] (a
//! button's, a tag's): one of saseon's `IconName`s, or an app's own glyph, an enum of its own that implements the trait
//! with the path of an SVG its asset source holds, given to saseon's behind it with `Assets::with`. `Icon` is for a glyph
//! that stands alone. The glyphs are compiled into [`Assets`](crate::assets::Assets), from `saseon-assets`.

use std::sync::Arc;

use gpui::{
    App, ElementId, Image, ImageFormat, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled as _,
    Window, div, img, prelude::FluentBuilder as _, svg,
};

use crate::styled::StyledExt as _;
use crate::theme::ActiveTheme as _;
use crate::theme::sized;
use crate::tooltip;
use crate::{Sizable, component::Size};

pub use saseon_assets::{IconName, IconNamed};

/// A glyph, 20px unless sized, in the muted ink, as GPUI Kit's `Icon::new(icon)`. Given a name
/// ([`Self::accessibility_label`]) it stands alone as a status: an image read by that name, which a tooltip shows under
/// the pointer. Without one it is a picture beside words that say it, and assistive technology passes it by.
///
/// It is [`Sizable`], as Kit's is: 12, 16, 20 (the default) and 24px, and `Styled`: a size or a colour the app sets is
/// laid over it, the colour on the glyph too. Its id is its glyph's path unless [`Self::id`] gives another, as two named
/// icons of one glyph in a window need.
#[derive(Clone, IntoElement)]
pub struct Icon {
    id: ElementId,
    glyph: SharedString,
    data: Option<Arc<[u8]>>,
    name: SharedString,
    size: Size,
    style: StyleRefinement,
    rotation: Option<gpui::Radians>,
}

/// An icon with no glyph yet, for [`Icon::path`] or [`Icon::data`] to give it one, as GPUI Kit's `Icon::default()`.
impl Default for Icon {
    fn default() -> Self {
        Self::new(SharedString::default()).id("icon")
    }
}

/// A glyph by its name, its id its path, as GPUI Kit's `Icon` is made from an `IconName`.
impl<T: IconNamed> From<T> for Icon {
    fn from(icon: T) -> Self {
        Self::new(icon)
    }
}

/// The path a part draws `icon` from: its glyph's, or the place saseon's asset source keeps its SVG bytes in
/// ([`saseon_assets::hold`]). A part draws it in its own ink and size, as it draws its own glyphs.
pub(crate) fn glyph(icon: impl Into<Icon>) -> SharedString {
    let icon = icon.into();
    match icon.data {
        Some(data) => saseon_assets::hold(data),
        None => icon.glyph,
    }
}

impl Icon {
    /// `icon`: one of saseon's [`IconName`]s or an app's own [`IconNamed`] glyph, which its asset source holds
    /// (`Assets::with`).
    pub fn new(icon: impl IconNamed) -> Self {
        let glyph = icon.path();
        Self {
            id: ElementId::Name(glyph.clone()),
            glyph,
            data: None,
            name: SharedString::default(),
            size: Size::Medium,
            style: StyleRefinement::default(),
            rotation: None,
        }
    }

    /// A stable id that keeps its tooltip apart from another icon's of the same glyph.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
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
    /// colours by default. An explicit text colour draws the SVG as a mask.
    #[must_use]
    pub fn data(mut self, data: &[u8]) -> Self {
        self.data = Some(Arc::from(data));
        self
    }

    /// Turns the glyph by `rotation` about its centre, as GPUI Kit's.
    #[must_use]
    pub fn rotate(mut self, rotation: impl Into<gpui::Radians>) -> Self {
        self.rotation = Some(rotation.into());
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

/// The SVG `data`, turned by `rotation` about the centre of its view box: GPUI draws a picture as it is, so the turn
/// is written into it.
fn turned(data: &[u8], rotation: Option<gpui::Radians>) -> Vec<u8> {
    let Some(rotation) = rotation else {
        return data.to_vec();
    };
    let Ok(text) = std::str::from_utf8(data) else {
        return data.to_vec();
    };
    let (Some(open), Some(close)) = (text.find("<svg"), text.rfind("</svg>")) else {
        return data.to_vec();
    };
    let Some(end) = text[open..].find('>').map(|end| open + end + 1) else {
        return data.to_vec();
    };
    let tag = &text[open..end];
    let numbers: Vec<f32> = tag
        .split("viewBox=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .map_or_else(Vec::new, |view| {
            view.split([' ', ','])
                .filter_map(|n| n.parse().ok())
                .collect()
        });
    let (x, y) = match numbers[..] {
        [left, top, width, height] => (left + width / 2., top + height / 2.),
        _ => (12., 12.),
    };
    let degrees = rotation.0.to_degrees();
    format!(
        "{}<g transform=\"rotate({degrees} {x} {y})\">{}</g>{}",
        &text[..end],
        &text[end..close],
        &text[close..]
    )
    .into_bytes()
}

/// The side of the glyph at `size`.
fn side(size: Size) -> f32 {
    match size {
        Size::XSmall => 12.,
        Size::Small => 16.,
        Size::Large => 24.,
        Size::Medium => 20.,
        // A side given in pixels is that side, as GPUI Kit's icon takes it.
        Size::Size(given) => f32::from(given),
    }
}

/// The glyph at four sizes.
impl Sizable for Icon {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl gpui::Styled for Icon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// An icon held as a view, for [`Icon::view`].
impl gpui::Render for Icon {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        self.clone()
    }
}

impl Icon {
    /// The icon as a view of its own, as GPUI Kit's: an entity a part keeps and draws again without making it.
    pub fn view(self, cx: &mut App) -> gpui::Entity<Self> {
        gpui::AppContext::new(cx, |_| self)
    }
}

/// A name as a view of its own, GPUI Kit's `IconNameExt`: `IconName::Search.view(cx)` is
/// `Icon::new(IconName::Search).view(cx)`.
pub trait IconNameExt {
    /// The icon as a view of its own: [`Icon::view`].
    fn view(self, cx: &mut App) -> gpui::Entity<Icon>;
}

impl IconNameExt for IconName {
    fn view(self, cx: &mut App) -> gpui::Entity<Icon> {
        Icon::new(self).view(cx)
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let named = !self.name.is_empty();
        let tint = self.style.text.color;
        let color = tint.unwrap_or(cx.theme().muted());
        let host = div()
            .id(self.id.clone())
            .when(named, |host| {
                host.role(Role::Image).aria_label(self.name.clone())
            })
            .size(sized(self.size, side(self.size)))
            .flex_none()
            .text_color(cx.theme().muted())
            .refine_style(&self.style)
            // GPUI draws an icon only in the colour set on the icon itself.
            .map(|host| match self.data {
                Some(data) if tint.is_some() => {
                    host.child(svg().size_full().data(&data).text_color(color).when_some(
                        self.rotation,
                        |glyph, rotation| {
                            glyph.with_transformation(gpui::Transformation::rotate(rotation))
                        },
                    ))
                }
                Some(data) => host.child(
                    img(Arc::new(Image::from_bytes(
                        ImageFormat::Svg,
                        turned(&data, self.rotation),
                    )))
                    .size_full(),
                ),
                None => host.child(
                    svg()
                        .size_full()
                        .path(self.glyph)
                        .text_color(color)
                        .when_some(self.rotation, |glyph, rotation| {
                            glyph.with_transformation(gpui::Transformation::rotate(rotation))
                        }),
                ),
            });
        #[cfg(feature = "test-support")]
        let host = crate::test::ControlTrace::watch(host, self.id.to_string(), None, cx);
        if !named {
            return host.into_any_element();
        }
        tooltip::with_tooltip(
            host,
            self.id,
            self.name,
            tooltip::Placement::Bottom,
            false,
            window,
            cx,
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::theme::{Scheme, Theme, ThemeMode};
    use gpui::px;

    /// GPUI Kit's shape: an icon with no name beside its words, which assistive technology passes by, and one sized
    /// and coloured by the app's style.
    struct Kit;

    impl Kit {
        fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
            Self
        }
    }

    impl Render for Kit {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .flex()
                .gap(px(8.))
                .bg(cx.theme().panel())
                .child(
                    div()
                        .debug_selector(|| "beside".into())
                        .flex()
                        .gap(px(4.))
                        .child(Icon::new(IconName::Check))
                        .child("Saved"),
                )
                .child(
                    div().debug_selector(|| "styled".into()).child(
                        Icon::new(IconName::Pulse)
                            .accessibility_label("Live")
                            .size_4()
                            .text_color(cx.theme().signal()),
                    ),
                )
        }
    }

    crate::test::states!(Kit::new, (200., 60.), ["beside", "styled"]);

    #[gpui::test]
    fn an_icon_without_a_name_is_passed_by(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, mut window) = crate::test::open(cx, Kit::new);
        window.run_until_parked();
        let tree = crate::test::a11y_tree(&mut window);
        assert!(tree.contains("Image \"Live\""), "{tree}");
        assert_eq!(tree.matches("Image").count(), 1, "{tree}");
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
                            Icon::new(IconName::Check)
                                .id(("size", at))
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

/// [`turned`], for the tests of other modules.
#[cfg(test)]
pub(crate) fn turned_for_test(data: &[u8], radians: f32) -> Vec<u8> {
    turned(data, Some(gpui::radians(radians)))
}
