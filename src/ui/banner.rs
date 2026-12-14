//! A notice strip across a view: what happened, what is under way, what asks for a look.

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, svg,
};

use crate::assets::Icon;
use crate::callback::Callback;
use crate::style::Styling as _;
use crate::text::Step;
use crate::theme::{Theme, Tone};
use crate::ui::button::{Button, ButtonSize};

/// What a banner says, which gives its line, its icon, and how assistive technology announces it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Notice {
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

impl Notice {
    const fn tone(self) -> Tone {
        match self {
            Self::Info => Tone::Signal,
            Self::Success => Tone::Success,
            Self::Warning => Tone::Warning,
            Self::Error => Tone::Error,
        }
    }

    const fn icon(self) -> Icon {
        match self {
            Self::Info => Icon::Info,
            Self::Success => Icon::Check,
            Self::Warning | Self::Error => Icon::Warn,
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
/// commands at its end and a close button when it can be dismissed. Assistive technology reads it as a status, or as
/// an alert for a warning or an error, named by its words.
#[derive(IntoElement)]
pub struct Banner {
    id: ElementId,
    text: SharedString,
    notice: Notice,
    icon: Option<Icon>,
    actions: Vec<AnyElement>,
    dismiss: Option<(SharedString, Callback<()>)>,
}

impl Banner {
    /// A banner with a stable id that says `text`.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            notice: Notice::Info,
            icon: None,
            actions: Vec::new(),
            dismiss: None,
        }
    }

    /// What the banner says: information by default.
    #[must_use]
    pub fn notice(mut self, notice: Notice) -> Self {
        self.notice = notice;
        self
    }

    /// Another icon than the one of its notice.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Add a command at the end, such as a small button.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Show a close button named `name` that runs `dismiss`.
    #[must_use]
    pub fn on_dismiss(
        mut self,
        name: impl Into<SharedString>,
        dismiss: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.dismiss = Some((name.into(), Box::new(dismiss)));
        self
    }
}

impl RenderOnce for Banner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let tone = theme.tone(self.notice.tone());
        let id = self.id;
        let selector = id.clone();
        div()
            .id(id.clone())
            .role(self.notice.role())
            .aria_label(self.text.clone())
            .debug_selector(move || selector.to_string())
            .flex()
            .items_center()
            .gap(px(10.))
            .w_full()
            .min_h(px(40.))
            .pl(px(12.))
            .pr(px(if self.dismiss.is_some() { 6. } else { 12. }))
            .py(px(6.))
            .bg(theme.panel)
            .border_1()
            .border_color(tone)
            .step(Step::Small)
            .tone(Tone::Ink, &theme)
            .child(
                svg()
                    .flex_none()
                    .path(self.icon.unwrap_or(self.notice.icon()).path())
                    .size(px(16.))
                    .text_color(tone),
            )
            .child(div().flex_1().min_w_0().child(self.text))
            .children(self.actions)
            .when_some(self.dismiss, |banner, (name, dismiss)| {
                banner.child(
                    Button::icon_only(
                        ElementId::Name(format!("{id}-dismiss").into()),
                        Icon::Close,
                        name,
                    )
                    .ghost()
                    .size(ButtonSize::Small)
                    .on_click(move |_, window, cx| dismiss(&(), window, cx)),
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
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};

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
                .child(Banner::new("saved", "Saved to the library").notice(Notice::Success))
                .child(Banner::new("update", "A new version is ready"))
                .child(Banner::new("space", "Little room left on the disk").notice(Notice::Warning))
                .when(self.shown, |column| {
                    column.child(
                        Banner::new("failed", "The download failed")
                            .notice(Notice::Error)
                            .action(Button::new("retry", "Retry").small().on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.retried += 1;
                                    cx.notify();
                                },
                            )))
                            .on_dismiss(
                                "Dismiss",
                                cx.listener(|this, (): &(), _, cx| {
                                    this.shown = false;
                                    cx.notify();
                                }),
                            ),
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
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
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
                testing::a11y_tree(&mut window),
                testing::boxes(&mut window, &BOXES)
            )
        );
        // The keyboard: Tab to Retry, Enter; Tab to the close button, Space.
        window.update(Window::focus_next);
        testing::press(&mut window, "enter");
        assert_eq!(probe.read_with(&window, |p, _| p.retried), 1);
        window.update(Window::focus_next);
        testing::press(&mut window, "space");
        assert!(!probe.read_with(&window, |p, _| p.shown));
        let at = window.debug_bounds("space").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
    }

    #[test]
    fn the_banners_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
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
