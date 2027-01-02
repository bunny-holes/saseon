//! A short label that stands in a line and only says: a state, a kind, a version.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled as _,
    Window, div, prelude::FluentBuilder as _,
};
use gpui_base::StyledExt as _;

use crate::a11y::static_text;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{Sizable, component::Size};

/// What a [`Tag`] says, which gives its colours: GPUI Kit's `TagVariant`, each in a role of saseon's scheme. Kit's
/// `Color` and `Custom` variants take colours of their own, which saseon never does: its colours come from the theme.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TagVariant {
    /// The accent: the one that calls the eye.
    Primary,
    /// Quiet: `panel2` filled, the hair as its line.
    #[default]
    Secondary,
    /// The error role: what failed or destroys.
    Danger,
    /// The success role.
    Success,
    /// The warning role.
    Warning,
    /// The plate: a notice that only informs.
    Info,
}

impl TagVariant {
    /// The fill of a filled tag, which carries its ink.
    const fn fill(self) -> Fill {
        match self {
            Self::Primary => Fill::Accent,
            Self::Secondary => Fill::Panel2,
            Self::Danger => Fill::Error,
            Self::Success => Fill::Success,
            Self::Warning => Fill::Warning,
            Self::Info => Fill::Plate,
        }
    }

    /// The tone of an outlined tag's words and line, which reads on the panel and the ground.
    const fn tone(self) -> Tone {
        match self {
            Self::Primary => Tone::Signal,
            Self::Secondary => Tone::Muted,
            Self::Danger => Tone::Error,
            Self::Success => Tone::Success,
            Self::Warning => Tone::Warning,
            Self::Info => Tone::Ink,
        }
    }
}

/// GPUI Kit's `Tag` in saseon's lines: a short label in a square box, filled in its variant's role or, with
/// [`Self::outline`], drawn as a 1px line with its words in the role's tone. It takes no focus and does nothing when
/// pressed; a label a person acts on is a [`Chip`](crate::chip::Chip). It holds its words as children, as Kit's does,
/// and is read to assistive technology by [`Self::accessibility_label`], the words it shows, since GPUI puts no text
/// of a box in the accessibility tree; two tags with the same words stand in holders with their own ids. Two sizes: [`Size::Medium`], 24px high, and [`Size::Small`], 20px.
///
/// ```
/// use saseon::{IntoElement, ParentElement as _};
/// use saseon::tag::Tag;
///
/// # fn view() -> impl IntoElement {
/// Tag::success().outline().accessibility_label("Synced").child("Synced")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Tag {
    variant: TagVariant,
    outline: bool,
    size: Size,
    name: SharedString,
    style: gpui::StyleRefinement,
    children: Vec<AnyElement>,
}

impl Default for Tag {
    fn default() -> Self {
        Self::new()
    }
}

impl Tag {
    /// A [`TagVariant::Secondary`] tag.
    pub fn new() -> Self {
        Self {
            variant: TagVariant::default(),
            outline: false,
            size: Size::Medium,
            name: SharedString::default(),
            style: gpui::StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// A [`TagVariant::Primary`] tag.
    pub fn primary() -> Self {
        Self::new().with_variant(TagVariant::Primary)
    }

    /// A [`TagVariant::Secondary`] tag.
    pub fn secondary() -> Self {
        Self::new().with_variant(TagVariant::Secondary)
    }

    /// A [`TagVariant::Danger`] tag.
    pub fn danger() -> Self {
        Self::new().with_variant(TagVariant::Danger)
    }

    /// A [`TagVariant::Success`] tag.
    pub fn success() -> Self {
        Self::new().with_variant(TagVariant::Success)
    }

    /// A [`TagVariant::Warning`] tag.
    pub fn warning() -> Self {
        Self::new().with_variant(TagVariant::Warning)
    }

    /// A [`TagVariant::Info`] tag.
    pub fn info() -> Self {
        Self::new().with_variant(TagVariant::Info)
    }

    /// Draws the tag as `variant` says.
    #[must_use]
    pub fn with_variant(mut self, variant: TagVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Draws the tag as a line in its role's tone, with no fill.
    #[must_use]
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }
    /// GPUI Kit's rounded corners: a tag in the line language keeps its cut corner, so the radius is taken and not
    /// drawn.
    #[must_use]
    pub fn rounded(self, _radius: impl Into<gpui::AbsoluteLength>) -> Self {
        self
    }

    /// GPUI Kit's pill: a tag in the line language keeps its cut corner, so it is taken and not drawn.
    #[must_use]
    pub fn rounded_full(self) -> Self {
        self
    }

    /// What assistive technology reads: the words the tag shows.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }
}

impl ParentElement for Tag {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl gpui::Styled for Tag {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl Sizable for Tag {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Tag {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        debug_assert!(
            !self.name.is_empty(),
            "a tag is read by its accessibility_label"
        );
        let theme = *cx.theme();
        let height = match self.size {
            Size::Small | Size::XSmall => 20.,
            _ => 24.,
        };
        let tag = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_by(Space::Tight)
            .h(unit(height))
            .pad_x(Space::Near)
            .border_1()
            .when(theme.is_quiet(), |tag| tag.rounded(unit(4.)))
            .step(Step::Label)
            .whitespace_nowrap()
            .map(|tag| {
                if self.outline {
                    let tone = theme.tone(self.variant.tone());
                    let line = if theme.is_quiet() { theme.edge() } else { tone };
                    tag.border_color(line).text_color(tone)
                } else {
                    let (back, _) = theme.fill(self.variant.fill());
                    let line = match self.variant {
                        TagVariant::Secondary => theme.hair(),
                        _ => back,
                    };
                    tag.fill(self.variant.fill(), &theme).border_color(line)
                }
            })
            .refine_style(&self.style)
            .children(self.children);
        static_text(
            ElementId::Name(format!("tag: {}", self.name).into()),
            self.name,
            tag,
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, InteractiveElement as _, Render, TestAppContext,
        VisualTestContext, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};
    use gpui::px;

    const VARIANTS: [(TagVariant, &str); 6] = [
        (TagVariant::Primary, "Primary"),
        (TagVariant::Secondary, "Secondary"),
        (TagVariant::Danger, "Danger"),
        (TagVariant::Success, "Success"),
        (TagVariant::Warning, "Warning"),
        (TagVariant::Info, "Info"),
    ];

    /// Each variant filled, then outlined, then small.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            // Tags with the same words are told apart by an id on what holds them.
            let line = |outline: bool, size: Size| {
                div()
                    .id(SharedString::from(format!("{outline} {size:?}")))
                    .flex()
                    .gap(px(8.))
                    .children(VARIANTS.map(|(variant, name)| {
                        let tag = Tag::new()
                            .with_variant(variant)
                            .with_size(size)
                            .accessibility_label(name)
                            .child(name);
                        if outline { tag.outline() } else { tag }
                    }))
            };
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .bg(cx.theme().panel())
                .child(line(false, Size::Medium))
                .child(line(true, Size::Medium))
                .child(line(false, Size::Small))
        }
    }

    #[gpui::test]
    fn a_tag_is_read_as_its_words(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!("structure", test::a11y_tree(&mut window));
    }

    #[test]
    fn tags_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(560.), px(100.)), |_, cx| cx.new(|_| Probe))
            );
        }
    }
}
