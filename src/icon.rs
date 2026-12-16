//! The icons of the line language: [`IconName`], each glyph by its name, and [`Icon`], a glyph drawn as a status with
//! its name, which a screen reader says and a tooltip shows. A control draws its own icon from an [`IconNamed`] (a
//! button's, a tag's): one of saseon's `IconName`s, or an app's own glyph, an enum of its own that implements the trait
//! with the path of an SVG its asset source holds, given to saseon's behind it with `Assets::with`. `Icon` is for a glyph
//! that stands alone. The glyphs are compiled into [`Assets`](crate::assets::Assets), from `saseon-assets`.

use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px, svg,
};

use crate::theme::ActiveTheme as _;
use crate::tooltip;

pub use saseon_assets::{IconName, IconNamed};

/// A glyph that stands alone as a status, 20px in the muted ink: not interactive, read by the name
/// [`Self::accessibility_label`] gives it, which a tooltip shows under the pointer.
///
/// GPUI Kit's `Icon::new(icon)` takes no id: Kit's is a glyph alone. saseon's is in the accessibility tree and keeps a
/// tooltip, which GPUI gives only an element with an id, so it takes its id in `new`, as Kit's parts with state do. It has
/// one size, 20px: GPUI Kit's icon is [`Sizable`](crate::Sizable) because its parts draw their glyphs with it, where
/// saseon's parts draw theirs at their own size. saseon's takes the trait when a status glyph has a second size.
#[derive(IntoElement)]
pub struct Icon {
    id: ElementId,
    glyph: SharedString,
    name: SharedString,
}

impl Icon {
    /// `icon`, with a stable id that keeps its tooltip apart from others': one of saseon's [`IconName`]s or an app's
    /// own [`IconNamed`] glyph, which its asset source holds (`Assets::with`).
    pub fn new(id: impl Into<ElementId>, icon: impl IconNamed) -> Self {
        Self {
            id: id.into(),
            glyph: icon.path(),
            name: SharedString::default(),
        }
    }

    /// Draws the SVG at `path` in the app's asset source in place of the glyph it was given, as GPUI Kit's
    /// `Icon::path` does.
    #[must_use]
    pub fn path(mut self, path: impl Into<SharedString>) -> Self {
        self.glyph = path.into();
        self
    }

    /// The name assistive technology says and the tooltip shows: the state the glyph stands for.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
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
            .size(px(20.))
            .flex_none()
            .text_color(cx.theme().muted())
            // GPUI draws an icon only in the colour set on the icon itself.
            .child(
                svg()
                    .size_full()
                    .path(self.glyph)
                    .text_color(cx.theme().muted()),
            );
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
