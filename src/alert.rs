//! A notice strip across a view: what happened, what is under way, what asks for a look.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, svg,
};

use crate::button::{Button, ButtonVariants as _};
use crate::callback::Callback;
use crate::icon::{IconName, IconNamed};
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

/// What an alert says, which gives its line, its icon, and how assistive technology announces it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[non_exhaustive]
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
/// commands at its end and a close button when it can be closed. Assistive technology reads it as a status, or as
/// an alert for a warning or an error, named by its words.
///
/// It is [`Sizable`], as GPUI Kit's alert is: Medium, the default, is the draft's 40px strip; Small is 32px with its icon
/// at 14px, and Large 48px in the body step with its icon at 20px.
#[derive(IntoElement)]
pub struct Alert {
    id: ElementId,
    text: SharedString,
    variant: AlertVariant,
    icon: Option<SharedString>,
    actions: Vec<AnyElement>,
    close: Option<Callback<ClickEvent>>,
    close_label: SharedString,
    size: Size,
}

impl Alert {
    /// An alert with a stable id that says `text`.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            variant: AlertVariant::Info,
            icon: None,
            actions: Vec::new(),
            close: None,
            close_label: SharedString::new_static("Dismiss"),
            size: Size::Medium,
        }
    }

    /// What the alert says: information by default.
    #[must_use]
    pub fn with_variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Another icon than the one of its variant.
    #[must_use]
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon = Some(icon.path());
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

impl RenderOnce for Alert {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let measures = Measures::of(self.size);
        let tone = theme.tone(self.variant.tone());
        let id = self.id;
        let selector = id.clone();
        div()
            .id(id.clone())
            .role(self.variant.role())
            .aria_label(self.text.clone())
            .debug_selector(move || selector.to_string())
            .flex()
            .items_center()
            .gap(px(measures.gap))
            .w_full()
            .min_h(px(measures.height))
            .pl(px(measures.inset))
            .pr(px(if self.close.is_some() {
                6.
            } else {
                measures.inset
            }))
            .py(px(measures.inset / 2.))
            .bg(theme.panel())
            .border_1()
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
                    .size(px(measures.icon))
                    .text_color(tone),
            )
            .child(div().flex_1().min_w_0().child(self.text))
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
