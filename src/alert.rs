//! A notice strip across a view: what happened, what is under way, what asks for a look.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled as _, Window, div, prelude::FluentBuilder as _, svg,
};

use crate::button::{Button, ButtonVariants as _};
use crate::callback::Callback;
use crate::icon::IconName;
use crate::styled::StyledExt as _;
use crate::styled::ThemeStyled as _;
use crate::text::{Step, Text};
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

/// What an alert says, which gives its line, its icon, and how assistive technology announces it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AlertVariant {
    /// Something to know, in the signal colour: a status.
    #[default]
    Info,
    /// Something went well: a status.
    Success,
    /// Something asks for a look: an alert.
    Warning,
    /// Something failed: an alert.
    Error,
}

impl AlertVariant {
    const fn tone(self) -> Tone {
        match self {
            Self::Info => Tone::Signal,
            Self::Success => Tone::Success,
            Self::Warning => Tone::Warning,
            Self::Error => Tone::Error,
        }
    }

    const fn icon(self) -> IconName {
        match self {
            Self::Info => IconName::Info,
            Self::Success => IconName::Check,
            Self::Warning | Self::Error => IconName::Warn,
        }
    }

    const fn role(self) -> Role {
        match self {
            Self::Info | Self::Success => Role::Status,
            Self::Warning | Self::Error => Role::Alert,
        }
    }
}

/// A strip across a view on the panel, edged in the colour of what it says, with that colour's icon, the words in ink,
/// commands at its end and a close button when it can be closed. A title ([`Self::title`]) stands over the words, which
/// may be rich text (`text::markdown`); a banner ([`Self::banner`]) runs edge to edge, lined only below, and shows no
/// title. Assistive technology reads it as a status, or as an alert for a warning or an error, named by its title and
/// its words.
///
/// It is [`Sizable`], as GPUI Kit's alert is: Medium, the default, is the draft's 40px strip; Small is 32px with its icon
/// at 14px, and Large 48px in the body step with its icon at 20px.
#[derive(IntoElement)]
pub struct Alert {
    id: ElementId,
    text: Text,
    title: Option<SharedString>,
    banner: bool,
    visible: bool,
    style: StyleRefinement,
    variant: AlertVariant,
    icon: Option<SharedString>,
    actions: Vec<AnyElement>,
    close: Option<Callback<ClickEvent>>,
    close_label: SharedString,
    size: Size,
}

impl Alert {
    /// An alert with a stable id that says `text`: words, or rich text such as `text::markdown`'s.
    pub fn new(id: impl Into<ElementId>, text: impl Into<Text>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            title: None,
            banner: false,
            visible: true,
            style: StyleRefinement::default(),
            variant: AlertVariant::Info,
            icon: None,
            actions: Vec::new(),
            close: None,
            close_label: SharedString::new_static("Dismiss"),
            size: Size::Medium,
        }
    }

    /// An alert of [`AlertVariant::Info`], as GPUI Kit's `Alert::info`.
    pub fn info(id: impl Into<ElementId>, text: impl Into<Text>) -> Self {
        Self::new(id, text).with_variant(AlertVariant::Info)
    }

    /// An alert of [`AlertVariant::Success`].
    pub fn success(id: impl Into<ElementId>, text: impl Into<Text>) -> Self {
        Self::new(id, text).with_variant(AlertVariant::Success)
    }

    /// An alert of [`AlertVariant::Warning`].
    pub fn warning(id: impl Into<ElementId>, text: impl Into<Text>) -> Self {
        Self::new(id, text).with_variant(AlertVariant::Warning)
    }

    /// An alert of [`AlertVariant::Error`].
    pub fn error(id: impl Into<ElementId>, text: impl Into<Text>) -> Self {
        Self::new(id, text).with_variant(AlertVariant::Error)
    }

    /// A title over the words, in the body step. A banner shows none.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A banner: the strip runs the container's width, lined only below, and shows no title.
    #[must_use]
    pub fn banner(mut self) -> Self {
        self.banner = true;
        self
    }

    /// Whether it is drawn: an alert that is not visible takes no room.
    #[must_use]
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// What the alert says: information by default.
    #[must_use]
    pub fn with_variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Another icon than the one of its variant.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// Add a command at the end, such as a small button.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Show a close button that runs `close`, named by [`Self::close_label`] for assistive technology and in its
    /// tooltip.
    #[must_use]
    pub fn on_close(
        mut self,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close = Some(Box::new(close));
        self
    }

    /// The close button's name in the app's language: "Dismiss" until it is given.
    #[must_use]
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = label.into();
        self
    }
}

/// The measures of an alert at one size.
struct Measures {
    height: f32,
    inset: f32,
    gap: f32,
    icon: f32,
    step: Step,
}

impl Measures {
    /// The measures at `size`: the draft's at Medium.
    const fn of(size: Size) -> Self {
        match size {
            Size::XSmall | Size::Small => Self {
                height: 32.,
                inset: 8.,
                gap: 8.,
                icon: 14.,
                step: Step::Small,
            },
            Size::Large => Self {
                height: 48.,
                inset: 16.,
                gap: 12.,
                icon: 20.,
                step: Step::Body,
            },
            Size::Medium | Size::Size(_) => Self {
                height: 40.,
                inset: 12.,
                gap: 10.,
                icon: 16.,
                step: Step::Small,
            },
        }
    }
}

/// The strip at three sizes; `XSmall` is Small.
impl Sizable for Alert {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl gpui::Styled for Alert {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Alert {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.visible {
            return div().into_any_element();
        }
        let theme = *cx.theme();
        let measures = Measures::of(self.size);
        let tone = theme.tone(self.variant.tone());
        let id = self.id;
        let selector = id.clone();
        let words = self.text.get_text(cx);
        let title = self.title.filter(|_| !self.banner);
        let name: SharedString = match &title {
            Some(title) if !words.is_empty() => format!("{title}: {words}").into(),
            Some(title) => title.clone(),
            None => words,
        };
        let tall = title.is_some() || matches!(self.text, Text::TextView(_));
        // The icon stands level with the first line: the title's, or the words'.
        let first = if title.is_some() {
            Step::Body
        } else {
            measures.step
        };
        let lead = (first.font().2 - measures.icon).max(0.) / 2.;
        div()
            .id(id.clone())
            .role(self.variant.role())
            .aria_label(name)
            .debug_selector(move || selector.to_string())
            .flex()
            .map(|strip| {
                if tall {
                    strip.items_start()
                } else {
                    strip.items_center()
                }
            })
            .gap(unit(measures.gap))
            .w_full()
            .min_h(unit(measures.height))
            .pl(unit(measures.inset))
            .pr(unit(if self.close.is_some() {
                6.
            } else {
                measures.inset
            }))
            .py(unit(measures.inset / 2.))
            .bg(theme.panel())
            .map(|strip| {
                if self.banner {
                    strip.border_b_1()
                } else {
                    strip.border_1().rounded(crate::draw::Radius::Row)
                }
            })
            .border_color(tone)
            .step(measures.step)
            .tone(Tone::Ink, &theme)
            .child(
                svg()
                    .flex_none()
                    .path(
                        self.icon
                            .unwrap_or_else(|| self.variant.icon().path().into()),
                    )
                    .size(unit(measures.icon))
                    .when(tall, |icon| icon.mt(unit(lead)))
                    .text_color(tone),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(unit(2.))
                    .when_some(title, |words, title| {
                        words.child(
                            div()
                                .step(Step::Body)
                                .font_weight(FontWeight::MEDIUM)
                                .child(title),
                        )
                    })
                    .child(self.text),
            )
            .children(self.actions)
            .when_some(self.close, |banner, close| {
                banner.child(
                    Button::icon_only(
                        ElementId::Name(format!("{id}-dismiss").into()),
                        IconName::Close,
                        self.close_label,
                    )
                    .ghost()
                    .with_size(Size::Small)
                    .on_click(move |event, window, cx| close(event, window, cx)),
                )
            })
            .refine_style(&self.style)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, Render, TestAppContext, VisualTestContext, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};
    use gpui::px;

    struct Probe {
        shown: bool,
        retried: usize,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .w(px(360.))
                .h_full()
                .child(
                    Alert::new("saved", "Saved to the library").with_variant(AlertVariant::Success),
                )
                .child(Alert::new("update", "A new version is ready"))
                .child(
                    Alert::new("space", "Little room left on the disk")
                        .with_variant(AlertVariant::Warning),
                )
                .when(self.shown, |column| {
                    column.child(
                        Alert::new("failed", "The download failed")
                            .with_variant(AlertVariant::Error)
                            .action(Button::new("retry").label("Retry").small().on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.retried += 1;
                                    cx.notify();
                                }),
                            ))
                            .on_close(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.shown = false;
                                cx.notify();
                            })),
                    )
                })
        }
    }

    const BOXES: [&str; 6] = [
        "saved",
        "update",
        "space",
        "failed",
        "retry",
        "failed-dismiss",
    ];

    #[gpui::test]
    fn a_banner_runs_its_command_and_goes_when_dismissed(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe {
            shown: true,
            retried: 0,
        });
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
        // The keyboard: Tab to Retry, Enter; Tab to the close button, Space.
        window.update(Window::focus_next);
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |p, _| p.retried), 1);
        window.update(Window::focus_next);
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(!probe.read_with(&window, |p, _| p.shown));
        let at = window.debug_bounds("space").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
    }

    /// An alert whose close button the app names in its own language.
    struct Named;

    impl Render for Named {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(360.)).child(
                Alert::new("failed", "내려받지 못했습니다")
                    .close_label("닫기")
                    .on_close(|_, _, _| {}),
            )
        }
    }

    #[gpui::test]
    fn the_close_button_takes_the_name_the_app_gives(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| Named);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        let tree = test::a11y_tree(&mut window);
        assert!(tree.contains("닫기"), "{tree}");
        assert!(!tree.contains("Dismiss"), "{tree}");
    }

    #[test]
    fn the_banners_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(360.), px(200.)), |_, cx| {
                cx.new(|_| Probe {
                    shown: true,
                    retried: 0,
                })
            });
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

    use super::Alert;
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
                .w(px(320.))
                .children(
                    [Size::XSmall, Size::Small, Size::Medium, Size::Large]
                        .into_iter()
                        .enumerate()
                        .map(|(at, size)| Alert::new(("size", at), "Saved").with_size(size)),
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
            scene.draw(size(px(336.), px(200.)), |_, cx| cx.new(|_| Sizes))
        );
    }
}

#[cfg(test)]
mod kit_shape {
    use gpui::{Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px};

    use super::Alert;
    use crate::text::markdown;

    /// GPUI Kit's alerts: a title over rich words, the variants' constructors, a banner, one not visible.
    struct Probe;

    impl Probe {
        fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
            Self
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .w(px(360.))
                .child(
                    Alert::error(
                        "titled",
                        markdown("Check the card.\n- Ensure the funds\n- Verify the address"),
                    )
                    .title("Payment failed"),
                )
                .child(Alert::success("plain", "Transfer submitted").title("Done"))
                .child(
                    Alert::warning("banner", "Key expires soon")
                        .banner()
                        .title("Not shown"),
                )
                .child(Alert::info("hidden", "Not drawn").visible(false))
        }
    }

    crate::test::states!(
        Probe::new,
        (376., 260.),
        ["titled", "plain", "banner", "hidden"]
    );
}
