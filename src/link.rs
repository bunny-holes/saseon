//! Words that take a person somewhere: to a page on the web, or to another place in the app.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _,
};

use crate::a11y::disabled;
use crate::callback::Callback;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::theme::ActiveTheme as _;
use crate::tooltip::{Placement, with_tooltip};

/// Words in the signal colour, underlined, that open an address or run an action: role link, one stop in the tab order,
/// answering the pointer and Enter. Under the pointer it turns to the ink colour. It sets no size of its own:
/// it takes the size and weight of the text round it. Put it on a panel: on the page's ground the signal colour does not
/// reach 4.5:1 in every scheme. Without [`Self::href`] or [`Self::on_click`] it is a disabled specimen.
#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    text: SharedString,
    name: Option<SharedString>,
    tip: Option<SharedString>,
    href: Option<SharedString>,
    action: Option<Callback<ClickEvent>>,
}

impl Link {
    /// A link with a stable id that says `text`.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            name: None,
            tip: None,
            href: None,
            action: None,
        }
    }

    /// Open `url` with the system, in the browser for a web address. Its tip shows the address.
    #[must_use]
    pub fn href(mut self, url: impl Into<SharedString>) -> Self {
        let url = url.into();
        self.tip.get_or_insert_with(|| url.clone());
        self.href = Some(url);
        self
    }

    /// Give assistive technology `name` instead of the words, when they alone do not say where the link goes.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Show `tip` as a tooltip under the pointer and the keyboard focus.
    #[must_use]
    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Run an action instead of opening an address.
    #[must_use]
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Box::new(action));
        self
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let focus = window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let selector = id.clone();
        let link = div()
            .id(id.clone())
            .debug_selector(move || selector.to_string())
            .role(Role::Link)
            .aria_label(self.name.unwrap_or_else(|| self.text.clone()))
            .relative()
            .flex_none()
            .whitespace_nowrap()
            .text_color(theme.signal)
            .underline()
            .child(self.text);
        #[cfg(feature = "test-support")]
        let link = crate::test::ControlTrace::watch(link, id.to_string(), Some(focus.clone()), cx);
        let action: Callback<ClickEvent> = match (self.action, self.href) {
            (Some(action), _) => action,
            (None, Some(url)) => Box::new(move |_, _, cx| cx.open_url(&url)),
            (None, None) => return disabled(link.text_color(theme.muted)).into_any_element(),
        };
        let keyboard = focus_visible(&focus, window);
        let link = link
            .track_focus(&focus)
            .cursor_pointer()
            .hover(move |style| style.text_color(theme.ink))
            .when(keyboard, |link| {
                link.child(focus_ring(Cut::default(), theme.ring))
            })
            .on_click({
                #[cfg(feature = "test-support")]
                let trace = id.clone();
                move |event, window, cx| {
                    #[cfg(feature = "test-support")]
                    crate::test::ControlTrace::activated(&trace, window, cx);
                    action(event, window, cx);
                }
            });
        match self.tip {
            Some(tip) => with_tooltip(link, id, tip, Placement::Bottom, keyboard, window, cx)
                .into_any_element(),
            None => link.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, MouseMoveEvent, PlatformInput, Render, TestAppContext,
        VisualTestContext, point, px, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::styled::StyledExt as _;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::text::Step;
    use crate::theme::{Scheme, Theme, ThemeMode, Tone};

    #[derive(Default)]
    struct Probe(usize);

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .p(px(8.))
                .step(Step::Body)
                .tone(Tone::Ink, &theme)
                .child(
                    div()
                        .flex()
                        .gap(px(4.))
                        .child("Read")
                        .child(
                            Link::new("guide", "the guide")
                                .tooltip("Opens the guide")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.0 += 1;
                                    cx.notify();
                                })),
                        )
                        .child("first."),
                )
                .child(
                    div()
                        .step(Step::Small)
                        .child(Link::new("site", "example.org").href("https://example.org")),
                )
                .child(Link::new("none", "Nowhere"))
        }
    }

    const BOXES: [&str; 4] = ["guide", "site", "none", "tip"];

    #[gpui::test]
    fn the_pointer_and_enter_follow_a_link(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        let at = window.debug_bounds("guide").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert_eq!(probe.read_with(&window, |p, _| p.0), 1);
        window.update(Window::focus_next);
        window.update(Window::focus_prev);
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |p, _| p.0), 2);
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
    }

    #[test]
    fn the_links_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(200.), px(90.)),
                |_, cx| cx.new(|_| Probe::default()),
                |window, cx| {
                    // Under the pointer: the address.
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(30.), px(42.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
