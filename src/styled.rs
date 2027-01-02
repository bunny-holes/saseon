//! saseon's look on any element that has a style, by name: [`ThemeStyled`] fills a box ([`Fill`]), draws its thin lines
//! and colours its text ([`Tone`]), sets its text in a [`Step`] and spaces it by a [`Space`]. It is the GPUI side of what `web/line.css` gives
//! a page as utilities (`bg-panel`, `text-muted`, `border-hair`), so an app lays saseon's look on its own boxes without
//! writing a colour, a size or a weight. It is GPUI Kit's `ThemeStyled`, the look that follows the theme, with saseon's
//! tokens.
//!
//! Beside it stand the behaviour layer's layout helpers, as Kit's `styled` gives them: [`StyledExt`] (`h_flex`, `v_flex`,
//! `paddings`, `margins`, `corner_radii`) and the free [`h_flex`] and [`v_flex`], which start a row or a column.

use gpui::Styled;
pub use gpui_base::{StyledExt, h_flex, v_flex};

use crate::draw::{Fade, Lift};
use crate::space::Space;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{Fill, Theme, Tone};

/// Which side of a box a rule is drawn on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    /// The top edge.
    Top,
    /// The right edge.
    Right,
    /// The bottom edge.
    Bottom,
    /// The left edge.
    Left,
    /// All four edges.
    Around,
}

/// saseon's look on an element, by name. Every method is a token or a step of the line language, so the look an
/// element takes this way follows the theme and the scheme as saseon's own parts do.
pub trait ThemeStyled: Styled + Sized {
    /// Fills the box with `fill` and colours its text as the fill wants it.
    #[must_use]
    fn fill(self, fill: Fill, theme: &Theme) -> Self {
        let (back, fore) = theme.fill(fill);
        self.bg(back).text_color(fore)
    }

    /// Colours the text in the box with `tone`.
    #[must_use]
    fn tone(self, tone: Tone, theme: &Theme) -> Self {
        self.text_color(theme.tone(tone))
    }

    /// Sets the text in the box in `step`: its font, size, weight and line height.
    #[must_use]
    fn step(self, step: Step) -> Self {
        let (family, size, line_height, weight) = step.font();
        self.font_family(family)
            .text_size(gpui::rems(size / 16.))
            .line_height(gpui::rems(line_height / 16.))
            .font_weight(weight)
    }

    /// Keeps the box's text to `lines` lines, the last ending in an ellipsis (`…`) where the text is cut: the draft's
    /// `line-clamp-2`. Text that fits is drawn whole. The text is cut only where it is drawn: give its whole as the
    /// element's name ([`static_text`](crate::a11y::static_text), `aria_label`), so a reader has all of it.
    #[must_use]
    fn clamp(self, lines: usize) -> Self {
        self.line_clamp(lines).text_ellipsis()
    }

    /// Sets the box's numbers in figures of one width (OpenType `tnum`), so a count, a time or a size that changes as
    /// it runs keeps its width digit for digit and moves nothing after it.
    #[must_use]
    fn tabular(self) -> Self {
        self.font_features(gpui::FontFeatures(std::sync::Arc::new(vec![(
            "tnum".to_owned(),
            1,
        )])))
    }

    /// Draws a 1px rule in `tone` on `side`, inside the box. A box has one colour for its rules: the last given.
    #[must_use]
    fn rule(self, side: Side, tone: Tone, theme: &Theme) -> Self {
        let ruled = self.border_color(theme.tone(tone));
        match side {
            Side::Top => ruled.border_t_1(),
            Side::Right => ruled.border_r_1(),
            Side::Bottom => ruled.border_b_1(),
            Side::Left => ruled.border_l_1(),
            Side::Around => ruled.border_1(),
        }
    }

    /// The gap between the box's children.
    #[must_use]
    fn gap_by(self, space: Space) -> Self {
        self.gap(unit(space.px()))
    }

    /// Padding on every side.
    #[must_use]
    fn pad(self, space: Space) -> Self {
        self.p(unit(space.px()))
    }

    /// Padding on the left and the right.
    #[must_use]
    fn pad_x(self, space: Space) -> Self {
        self.px(unit(space.px()))
    }

    /// Padding at the top and the bottom.
    #[must_use]
    fn pad_y(self, space: Space) -> Self {
        self.py(unit(space.px()))
    }

    /// Draws a picture faint, as a [`Card`](crate::card::Card) draws its own while its thing is out of reach: what it
    /// shows is no longer how things are. For a picture alone, since words drawn faint fall under the contrast they need.
    #[must_use]
    fn faint(self) -> Self {
        self.fade(Fade::Faint)
    }

    /// Draws the box as faint as `fade` says: a control that does nothing now, what the pointer carries.
    #[must_use]
    fn fade(self, fade: Fade) -> Self {
        self.opacity(fade.share())
    }

    /// GPUI Kit's look of a box that floats over the window, in saseon's: the panel, its text in the ink, a 1px ink
    /// line and the shadow of what floats. The cut corner a floating part of saseon's has needs a child; a box of the
    /// app's keeps square corners.
    #[must_use]
    fn popover_style(self, cx: &gpui::App) -> Self {
        let theme = crate::theme::ActiveTheme::theme(cx);
        self.bg(theme.panel())
            .text_color(theme.ink())
            .border_1()
            .border_color(theme.edge())
            .rounded(crate::popover::floating_outline(cx).radius())
            .shadow(crate::draw::box_shadows(
                crate::popover::floating_outline(cx),
                Lift::Float,
                theme.shadow(),
            ))
    }
}

impl<E: Styled> ThemeStyled for E {}

/// The behaviour layer's own, at the names GPUI Kit's `styled` gives them.
pub use gpui_base::{FocusableExt, RoleOverride, box_shadow};

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
        TestAppContext, VisualTestContext, Window, div, size,
    };

    use super::*;
    use crate::a11y::static_text;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{ActiveTheme as _, Scheme, ThemeMode};
    use gpui::px;

    const FILLS: [(Fill, &str); 10] = [
        (Fill::Ground, "ground"),
        (Fill::Panel, "panel"),
        (Fill::Panel2, "panel2"),
        (Fill::Plate, "plate"),
        (Fill::Accent, "accent"),
        (Fill::Success, "success"),
        (Fill::Warning, "warning"),
        (Fill::Error, "error"),
        (Fill::Selection, "selection"),
        (Fill::Veil, "veil"),
    ];

    const TONES: [(Tone, &str); 6] = [
        (Tone::Ink, "ink"),
        (Tone::Muted, "muted"),
        (Tone::Signal, "signal"),
        (Tone::Success, "success"),
        (Tone::Warning, "warning"),
        (Tone::Error, "error"),
    ];

    const SIDES: [(Side, &str); 5] = [
        (Side::Top, "top"),
        (Side::Right, "right"),
        (Side::Bottom, "bottom"),
        (Side::Left, "left"),
        (Side::Around, "around"),
    ];

    /// A box in each fill, a line in each tone and step, and a rule on each side.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap(px(4.))
                .fill(Fill::Panel, &theme)
                .child(div().flex().gap(px(2.)).children(FILLS.map(|(fill, name)| {
                    div()
                        .debug_selector(move || format!("fill-{name}"))
                        .p(px(2.))
                        .fill(fill, &theme)
                        .step(Step::Label)
                        .child("Aa")
                })))
                .child(div().flex().gap(px(4.)).children(TONES.map(|(tone, name)| {
                    div()
                        .debug_selector(move || format!("tone-{name}"))
                        .step(Step::Body)
                        .tone(tone, &theme)
                        .child("Aa")
                })))
                .child(div().flex().gap(px(4.)).children(SIDES.map(|(side, name)| {
                    div()
                        .debug_selector(move || format!("rule-{name}"))
                        .size(px(12.))
                        .rule(side, Tone::Hair, &theme)
                })))
                .children(Step::ALL.map(|step| {
                    let name = format!("{step:?}");
                    div()
                        .debug_selector({
                            let name = name.clone();
                            move || format!("step-{name}")
                        })
                        .step(step)
                        .child(static_text(
                            format!("step-{name}"),
                            name.clone(),
                            div().child(name),
                        ))
                }))
        }
    }

    #[test]
    fn fills_tones_rules_and_steps_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(320.), px(360.)), |_, cx| cx.new(|_| Probe))
            );
        }
    }

    #[test]
    fn a_faint_picture_keeps_a_share_of_itself() {
        assert_eq!(div().faint().style().opacity, Some(Fade::Faint.share()));
    }

    #[gpui::test]
    fn each_step_stands_as_tall_as_its_line(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        let selectors = [
            "fill-panel",
            "tone-ink",
            "rule-around",
            "step-Small",
            "step-Label",
            "step-Body",
            "step-Strong",
            "step-Lead",
            "step-Title",
            "step-Heading",
            "step-Figure",
            "step-Mono",
        ];
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &selectors)
            )
        );
        for step in Step::ALL {
            let (_, _, line_height, _) = step.font();
            let bounds = window
                .debug_bounds(Box::leak(format!("step-{step:?}").into_boxed_str()))
                .expect("each step is drawn");
            assert_eq!(f32::from(bounds.size.height), line_height, "{step:?}");
        }
    }

    #[test]
    fn every_fill_carries_text_that_reads_on_it() {
        for scheme in Scheme::ALL {
            for look in [ThemeMode::Light, ThemeMode::Dark] {
                let theme = Theme::new(scheme, look);
                for (fill, name) in FILLS {
                    let (back, fore) = theme.fill(fill);
                    // The veil lies over a picture; over white its text has the least contrast.
                    let back = if fill == Fill::Veil {
                        gpui::white().blend(back)
                    } else {
                        back
                    };
                    let ratio = test::contrast(fore, back);
                    assert!(
                        ratio >= 4.5,
                        "{} {look:?}: text on {name} is {ratio:.2}",
                        scheme.name()
                    );
                }
            }
        }
    }
}

/// GPUI Kit's parts are `Styled`: a width, a size or a margin the app sets is laid over how saseon draws them.
#[cfg(test)]
mod kit_styled {
    use gpui::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
        Window, div, px,
    };

    use crate::avatar::Avatar;
    use crate::checkbox::Checkbox;
    use crate::progress_circle::ProgressCircle;
    use crate::separator::Separator;
    use crate::skeleton::Skeleton;
    use crate::switch::Switch;
    use crate::theme::ActiveTheme as _;

    struct Probe;

    impl Probe {
        fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
            Self
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .p(px(8.))
                .bg(cx.theme().ground())
                .child(
                    div()
                        .debug_selector(|| "skeleton".into())
                        .w(px(160.))
                        .h(px(24.))
                        .child(
                            Skeleton::new()
                                .id("line")
                                .accessibility_label("Loading")
                                .w_2_3(),
                        ),
                )
                .child(
                    div()
                        .debug_selector(|| "avatar".into())
                        .child(Avatar::new().name("Ann Lee").size_12()),
                )
                .child(
                    div().debug_selector(|| "circle".into()).child(
                        ProgressCircle::new("done")
                            .accessibility_label("Done")
                            .value(40.)
                            .size_10(),
                    ),
                )
                .child(
                    div()
                        .debug_selector(|| "rule".into())
                        .w(px(200.))
                        .child(Separator::horizontal().mx(px(16.))),
                )
                .child(Checkbox::new("agree").label("Agree").ml(px(24.)))
                .child(Switch::new("wifi").label("Wi-Fi").w(px(200.)))
        }
    }

    crate::test::states!(
        Probe::new,
        (320., 320.),
        [
            "skeleton",
            "line",
            "avatar",
            "circle",
            "rule",
            "agree",
            "option-row"
        ]
    );
}

/// GPUI Kit's builders on parts drawn elsewhere: a custom command row, a large palette set to a width, a reversed
/// slider, a wrong time, a turned glyph and a picture, a ring with its words at its centre.
#[cfg(test)]
mod kit_builders {
    use gpui::InteractiveElement as _;
    use gpui::{
        AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
        Window, div, px, radians,
    };

    use crate::Sizable as _;
    use crate::command::{Command, CommandItem, CommandState};
    use crate::icon::{Icon, IconName};
    use crate::progress_circle::ProgressCircle;
    use crate::slider::{Slider, SliderState};
    use crate::theme::ActiveTheme as _;
    use crate::time_field::{TimeField, TimeFieldState};

    /// An arrow, drawn as a picture of its own.
    const ARROW: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M5 12h14" stroke="#000" /></svg>"##;

    struct Probe {
        command: Entity<CommandState>,
        slider: Entity<SliderState>,
        time: Entity<TimeFieldState>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                command: cx.new(|cx| CommandState::new(window, cx)),
                slider: cx.new(|_| {
                    SliderState::new()
                        .min(0.)
                        .max(100.)
                        .step(1.)
                        .default_value(30.)
                }),
                time: cx.new(|cx| TimeFieldState::new(window, cx)),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .p(px(8.))
                .bg(cx.theme().ground())
                .child(
                    Command::new(&self.command)
                        .large()
                        .w(px(300.))
                        .rounded(px(8.))
                        .item(CommandItem::new().label("Open").icon(IconName::Folder))
                        .item(CommandItem::new().label("Custom").child(|_, _| {
                            div()
                                .debug_selector(|| "custom-row".into())
                                .h(px(40.))
                                .child("A row of its own")
                        })),
                )
                .child(
                    div().debug_selector(|| "slider".into()).w(px(200.)).child(
                        Slider::new(&self.slider)
                            .accessibility_label("Left")
                            .reverse(),
                    ),
                )
                .child(
                    div()
                        .debug_selector(|| "time".into())
                        .child(TimeField::new(&self.time).invalid(true)),
                )
                .child(
                    div()
                        .debug_selector(|| "icons".into())
                        .flex()
                        .gap(px(8.))
                        .child(
                            Icon::new(IconName::ArrowUp)
                                .rotate(radians(std::f32::consts::FRAC_PI_2)),
                        )
                        .child(
                            Icon::default()
                                .data(ARROW)
                                .rotate(radians(std::f32::consts::FRAC_PI_2)),
                        ),
                )
                .child(
                    ProgressCircle::new("ring")
                        .accessibility_label("Upload")
                        .value(40.)
                        .size(px(48.))
                        .child(div().debug_selector(|| "ring-words".into()).child("40")),
                )
        }
    }

    crate::test::states!(
        Probe::new,
        (340., 420.),
        [
            "command",
            "custom-row",
            "slider",
            "time",
            "icons",
            "ring",
            "ring-words"
        ]
    );

    #[test]
    fn a_picture_is_turned_about_its_view_box() {
        let turned = String::from_utf8(super::super::icon::turned_for_test(
            ARROW,
            std::f32::consts::FRAC_PI_2,
        ))
        .expect("an svg is text");
        assert!(
            turned.contains(r#"<g transform="rotate(90 12 12)">"#),
            "{turned}"
        );
        assert!(turned.ends_with("</g></svg>"), "{turned}");
    }
}

#[cfg(test)]
mod kit_views {
    use gpui::{
        Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Render, Window,
        div,
    };

    use super::*;
    use crate::icon::{Icon, IconName};
    use crate::menu::DropdownMenu as _;
    use crate::sidebar::SidebarHeader;
    use crate::theme::ActiveTheme as _;
    use gpui::px;

    struct Probe {
        arrow: Entity<Icon>,
    }

    impl Probe {
        fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                arrow: Icon::new(IconName::ArrowRight).view(cx),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .size_full()
                .flex()
                .flex_col()
                .gap(px(8.))
                .bg(cx.theme().ground())
                .child(
                    div()
                        .debug_selector(|| "floating".to_owned())
                        .p(px(8.))
                        .popover_style(cx)
                        .child("Floats"),
                )
                .child(
                    div()
                        .debug_selector(|| "view".to_owned())
                        .child(self.arrow.clone()),
                )
                .child(
                    div()
                        .debug_selector(|| "header".to_owned())
                        .w(px(200.))
                        .child(
                            SidebarHeader::new()
                                .child("Workspace")
                                .dropdown_menu(|menu, _, _| menu.label("Switch")),
                        ),
                )
        }
    }

    crate::test::states!(Probe::new, (240., 160.), ["floating", "view", "header"]);
}
