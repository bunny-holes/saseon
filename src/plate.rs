//! What a window is about: a box of colour with its corner cut, on which everything reads.

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_base::StyledExt as _;

use crate::draw::{Chamfer, Cut, Lift, Outline};
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::styles::StyleSheet;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Fill, Tone, on_fill};

/// A box filled with a [`Fill`] and cut at its top right, for the one thing a window is about: this computer, the track
/// that plays. What stands on it is drawn in the look that reads there ([`Theme::on`](crate::theme::Theme::on)), so a
/// button on the accent has its line and its words in dark ink, and its pressed face in that ink too. A colour the app
/// puts on a child itself stays as it is: take it from `cx.theme().on(fill)`.
///
/// It stacks its children as a column and takes any style. Named, it is read as a group. It stands in the page; one that
/// stands over something, a drawing or a map, casts its shadow on it ([`Self::lift`]).
///
/// ```
/// use saseon::{IntoElement, ParentElement as _, div};
/// use saseon::button::Button;
/// use saseon::plate::Plate;
/// use saseon::styled::ThemeStyled as _;
/// use saseon::text::Step;
/// use saseon::theme::Fill;
///
/// # fn view() -> impl IntoElement {
/// Plate::new("this", Fill::Accent)
///     .accessibility_label("This computer")
///     .child(div().step(Step::Banner).child("studio-mac"))
///     .child(Button::new("stop").label("Stop sharing"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Plate {
    id: ElementId,
    fill: Fill,
    cut: Option<Cut>,
    lift: Option<Lift>,
    name: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Plate {
    /// An empty plate filled with `fill`, with a stable id, cut as deep as what a window is about is.
    pub fn new(id: impl Into<ElementId>, fill: Fill) -> Self {
        Self {
            id: id.into(),
            fill,
            cut: None,
            lift: None,
            name: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Cut it otherwise: a low one as a row is, `draw::cut(Chamfer::Row)`.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = Some(cut);
        self
    }

    /// Stand it over what is under it, a drawing, a map or a picture, as high as `lift` says: it casts its own shape there.
    /// A plate beside others in a page casts none.
    #[must_use]
    pub fn lift(mut self, lift: Lift) -> Self {
        self.lift = Some(lift);
        self
    }

    /// What assistive technology names the group.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }
}

impl ParentElement for Plate {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Plate {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Plate {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let fill = self.fill;
        let sheet = StyleSheet::current(cx);
        let style = sheet.plate;
        let shape = self.cut.map_or_else(
            || {
                style
                    .corner
                    .unwrap_or_else(|| sheet.corner(Chamfer::Plate, true))
                    .into()
            },
            Outline::Cut,
        );
        let selector = self.id.clone();
        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .when_some(self.name, |plate, name| {
                plate.role(Role::Group).aria_label(name)
            })
            .relative()
            .flex()
            .flex_col()
            .pad(style.padding.unwrap_or(Space::Margin))
            .when_some(style.gap, crate::styled::ThemeStyled::gap_by)
            .step(Step::Body)
            .tone(Tone::Ink, &theme.on(fill))
            .refine_style(&self.style)
            .children(self.lift.map(|lift| shape.shadow(lift, theme.shadow())))
            .child(shape.plate(Some(theme.fill(fill).0), None))
            .children(self.children.into_iter().map(|child| on_fill(fill, child)))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, px};

    use super::*;
    use crate::Sizable as _;
    use crate::button::{Button, ButtonVariants as _};
    use crate::component::Size;
    use crate::icon::IconName;
    use crate::lamp::{Lamp, LampState};
    use crate::meter::Meter;
    use crate::readout::Readout;
    use crate::switch::Switch;

    /// A plate of each fill that has a look of its own, each holding a name, a reading, a meter, a lamp and controls.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .size_full()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .p(px(8.))
                .bg(theme.ground())
                .children(
                    [
                        ("panel", Fill::Panel),
                        ("plate", Fill::Plate),
                        ("accent", Fill::Accent),
                        ("success", Fill::Success),
                        ("warning", Fill::Warning),
                        ("error", Fill::Error),
                    ]
                    .map(|(name, fill)| {
                        let id = |part: &str| ElementId::Name(format!("{name}-{part}").into());
                        Plate::new(name, fill)
                            .accessibility_label(name)
                            .w(px(300.))
                            .gap_by(Space::Near)
                            .child(div().step(Step::Banner).child(name))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_by(Space::Gap)
                                    .child(
                                        Readout::new(id("latency"))
                                            .label("Latency")
                                            .value("5")
                                            .unit("ms"),
                                    )
                                    .child(Lamp::new(id("lamp"), LampState::On, "On"))
                                    .child(
                                        Switch::new(id("switch"))
                                            .accessibility_label("Share")
                                            .checked(true),
                                    ),
                            )
                            .child(Meter::new(id("load")).value(64.).limit(80.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_by(Space::Near)
                                    .child(Button::new(id("line")).label("Line"))
                                    .child(Button::new(id("plate")).label("Plate").plate())
                                    .child(Button::new(id("ghost")).label("Ghost").ghost())
                                    .child(Button::dial(id("dial"), IconName::Power, "Power")),
                            )
                    }),
                )
        }
    }

    crate::test::states!(|_, _| Probe, (640., 760.), ["panel", "accent"]);

    /// A low one is cut as a row is, and a plate with no name has no role of its own.
    struct Low;

    impl Render for Low {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Plate::new("low", Fill::Accent)
                .cut(crate::draw::cut(Chamfer::Row))
                .child(Button::new("small").label("Small").with_size(Size::Small))
        }
    }

    #[gpui::test]
    fn a_plate_with_no_name_is_only_a_box(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (_, mut window) = crate::test::open(cx, |_, _| Low);
        let tree = crate::test::a11y_tree(&mut window);
        assert!(
            !tree.contains("Group") && tree.contains("Button \"Small\""),
            "{tree}"
        );
    }
}
