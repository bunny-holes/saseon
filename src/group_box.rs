//! A group box: related content under a title, on the panel, a step off it, or in a hair frame.

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_base::StyledExt as _;

use crate::draw::{Radius, plate};
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Tone};

/// How a [`GroupBox`]'s content stands: as it is, on a fill, or in a frame.
#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Hash)]
pub enum GroupBoxVariant {
    /// On the panel, without room around it.
    #[default]
    Normal,
    /// A plate a step off the panel, with room around it.
    Fill,
    /// In a hair frame, with room around it.
    Outline,
}

impl GroupBoxVariant {
    /// The variant named `name` (`"fill"`, `"outline"`; anything else is [`Self::Normal`]), as GPUI Kit's.
    #[expect(
        clippy::should_implement_trait,
        reason = "GPUI Kit's name, which cannot fail as `FromStr` would"
    )]
    pub fn from_str(name: &str) -> Self {
        match name.to_lowercase().as_str() {
            "fill" => Self::Fill,
            "outline" => Self::Outline,
            _ => Self::Normal,
        }
    }

    /// Its name, as GPUI Kit's: `"normal"`, `"fill"` or `"outline"`.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Normal => "normal",
            Self::Fill => "fill",
            Self::Outline => "outline",
        }
    }
}

/// The variants of a [`GroupBox`], as builders.
pub trait GroupBoxVariants: Sized {
    /// Draws it as `variant`.
    #[must_use]
    fn with_variant(self, variant: GroupBoxVariant) -> Self;

    /// [`GroupBoxVariant::Normal`].
    #[must_use]
    fn normal(self) -> Self {
        self.with_variant(GroupBoxVariant::Normal)
    }

    /// [`GroupBoxVariant::Fill`].
    #[must_use]
    fn fill(self) -> Self {
        self.with_variant(GroupBoxVariant::Fill)
    }

    /// [`GroupBoxVariant::Outline`].
    #[must_use]
    fn outline(self) -> Self {
        self.with_variant(GroupBoxVariant::Outline)
    }
}

/// Related content under a title, GPUI Kit's `GroupBox`: a muted label over the content, which stands on the panel,
/// on a fill a step off it, or in a hair frame ([`GroupBoxVariants`]), and a small muted line under it. Given a height,
/// its fill or its frame takes all of it, so boxes side by side end on one line. A screen reader reads it as a group,
/// named by [`Self::accessibility_label`].
#[derive(IntoElement)]
pub struct GroupBox {
    id: Option<ElementId>,
    variant: GroupBoxVariant,
    style: StyleRefinement,
    title_style: StyleRefinement,
    content_style: StyleRefinement,
    title: Option<AnyElement>,
    accessibility_label: Option<SharedString>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
}

impl GroupBox {
    /// An empty group without a title.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            variant: GroupBoxVariant::default(),
            style: StyleRefinement::default(),
            title_style: StyleRefinement::default(),
            content_style: StyleRefinement::default(),
            title: None,
            accessibility_label: None,
            children: Vec::new(),
            footer: None,
        }
    }

    /// Who it is; "group-box" unless told.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The label over the content.
    #[must_use]
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// What a screen reader reads for the group: its title's words.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// The title's style, over the muted label it is.
    #[must_use]
    pub fn title_style(mut self, style: StyleRefinement) -> Self {
        self.title_style = style;
        self
    }

    /// The content's style, over the fill or frame it stands in.
    #[must_use]
    pub fn content_style(mut self, style: StyleRefinement) -> Self {
        self.content_style = style;
        self
    }

    /// A small muted line under the content, at the title's edge.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl Default for GroupBox {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for GroupBox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for GroupBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl GroupBoxVariants for GroupBox {
    fn with_variant(mut self, variant: GroupBoxVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for GroupBox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let roomy = self.variant != GroupBoxVariant::Normal;
        let id = self.id.unwrap_or_else(|| "group-box".into());
        let selector = id.clone();
        div()
            .id(id)
            .debug_selector(|| selector.to_string())
            .role(Role::Group)
            .when_some(self.accessibility_label, |group, label| {
                group.aria_label(label)
            })
            .w_full()
            .flex()
            .flex_col()
            .gap_by(if roomy { Space::Gap } else { Space::Inset })
            .refine_style(&self.style)
            .when_some(self.title, |group, title| {
                group.child(
                    div()
                        .step(Step::Label)
                        .tone(Tone::Muted, &theme)
                        .refine_style(&self.title_style)
                        .child(title),
                )
            })
            .child(
                // A box given a height fills it.
                div()
                    .flex_grow(1.)
                    .flex()
                    .flex_col()
                    .gap_by(Space::Near)
                    .child(
                        div()
                            .flex_grow(1.)
                            .flex()
                            .flex_col()
                            .gap_by(Space::Inset)
                            .step(Step::Body)
                            .tone(Tone::Ink, &theme)
                            .when(self.variant == GroupBoxVariant::Fill, |content| {
                                content.relative().child(plate(
                                    Radius::Row,
                                    Some(theme.panel2()),
                                    None,
                                ))
                            })
                            .when(self.variant == GroupBoxVariant::Outline, |content| {
                                content
                                    .rounded(crate::draw::Radius::Row)
                                    .border_1()
                                    .border_color(theme.hair())
                            })
                            .when(roomy, |content| content.pad(Space::Inset))
                            .refine_style(&self.content_style)
                            .children(self.children),
                    )
                    .when_some(self.footer, |group, footer| {
                        group.child(
                            div()
                                .step(Step::Small)
                                .tone(Tone::Muted, &theme)
                                .child(footer),
                        )
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, px};

    use super::*;
    use crate::theme::{Scheme, Theme, ThemeMode};

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let group = |id: &'static str, variant: GroupBoxVariant| {
                GroupBox::new()
                    .id(id)
                    .with_variant(variant)
                    .title("Notifications")
                    .accessibility_label("Notifications")
                    .child("Sounds on")
                    .footer("Changes apply at once.")
            };
            div()
                .size_full()
                .p(px(8.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .bg(cx.theme().panel())
                .child(group("normal", GroupBoxVariant::Normal))
                .child(group("fill", GroupBoxVariant::Fill))
                .child(group("outline", GroupBoxVariant::Outline))
        }
    }

    crate::test::states!(|_, _| Probe, (280., 380.), ["normal", "fill", "outline"]);

    /// A box as high as the one beside it asks.
    struct Beside;

    impl Render for Beside {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(400.)).flex().child(div().h(px(200.))).child(
                GroupBox::new().outline().child(
                    div()
                        .debug_selector(|| "inside".into())
                        .flex_1()
                        .min_h(px(20.)),
                ),
            )
        }
    }

    #[gpui::test]
    fn a_box_given_a_height_fills_it(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, mut window) = crate::test::open(cx, |_, _| Beside);
        window.run_until_parked();
        let inside = window.debug_bounds("inside").expect("it is drawn");
        // All but the frame and the room in it.
        assert_eq!(inside.size.height, px(200. - 2. * (1. + Space::Inset.px())));
    }
}

#[cfg(test)]
mod names {
    use super::GroupBoxVariant;

    /// Each variant goes to GPUI Kit's name and back; a name Kit does not know is the normal one.
    #[test]
    fn each_variant_keeps_its_name() {
        for variant in [
            GroupBoxVariant::Normal,
            GroupBoxVariant::Fill,
            GroupBoxVariant::Outline,
        ] {
            assert_eq!(GroupBoxVariant::from_str(variant.as_str()), variant);
        }
        assert_eq!(GroupBoxVariant::from_str("Fill"), GroupBoxVariant::Fill);
        assert_eq!(GroupBoxVariant::from_str("card"), GroupBoxVariant::Normal);
    }
}
