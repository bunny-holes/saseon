//! Words that take a person somewhere: to a page on the web, or to another place in the app.

use std::any::type_name;

use gpui::{
    App, ClickEvent, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window, prelude::FluentBuilder as _,
};
use gpui_base as base;

use crate::Disableable;
use crate::callback::Callback;
use crate::draw::{Radius, focus_ring, focus_visible};
use crate::styled::StyledExt as _;
use crate::theme::ActiveTheme as _;
use crate::tooltip::{Placement, with_tooltip};

/// Words in the signal colour, underlined, that open an address or run an action: the behaviour layer's `Link`, role
/// link, one stop in the tab order, answering the pointer and Enter. Under the pointer it turns to the ink colour. It sets no size of its own:
/// it takes the size and weight of the text round it. Put it on a panel: on the page's ground the signal colour does not
/// reach 4.5:1 in every scheme. Without [`Self::href`] or [`Self::on_click`], or [`Disableable::disabled`], it is drawn
/// muted and is disabled: out of the tab order, deaf to the pointer and Enter.
#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    text: SharedString,
    name: Option<SharedString>,
    tip: Option<SharedString>,
    href: Option<SharedString>,
    action: Option<Callback<ClickEvent>>,
    quiet: bool,
    disabled: bool,
    style: gpui::StyleRefinement,
    children: Vec<gpui::AnyElement>,
}

impl Link {
    /// A link with a stable id, as GPUI Kit's: its words come with [`Self::label`], or as its children.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: SharedString::default(),
            name: None,
            tip: None,
            href: None,
            action: None,
            quiet: false,
            disabled: false,
            style: gpui::StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// The words it says, which are its accessible name too unless [`Self::accessibility_label`] gives another.
    #[must_use]
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    /// Muted and without its line until the pointer is on it: one of the places on the way to where a person is, which
    /// states a fact and does not call.
    #[cfg(feature = "parts")]
    pub(crate) fn quiet(mut self) -> Self {
        self.quiet = true;
        self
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

/// Mute the link and take it out of the tab order, even with an address or an action, as GPUI Kit's `disabled`.
impl Disableable for Link {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// As GPUI Kit's, what it holds is drawn after its [`Link::label`]; give it an [`Link::accessibility_label`] when that is
/// not its address.
impl gpui::ParentElement for Link {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
    }
}

/// As GPUI Kit's, what the app styles is laid over it: a size of text, a margin.
impl gpui::Styled for Link {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let focus = link_focus(&id, window, cx);
        let selector = id.clone();
        let link = base::Link::new(id.clone())
            .accessibility_label(
                self.name
                    .or_else(|| Some(self.text.clone()).filter(|text| !text.is_empty()))
                    .or_else(|| self.href.clone())
                    .unwrap_or_default(),
            )
            .debug_selector(move || selector.to_string())
            .relative()
            .flex_none()
            .whitespace_nowrap()
            .map(|link| {
                if self.quiet {
                    link.text_color(theme.muted())
                } else {
                    link.text_color(theme.signal()).underline()
                }
            })
            .refine_style(&self.style)
            .when(!self.text.is_empty(), |link| link.child(self.text.clone()))
            .children(self.children);
        #[cfg(feature = "test-support")]
        let link = crate::test::ControlTrace::watch(link, id.to_string(), Some(focus.clone()), cx);
        let (link, action) = match (self.action, self.href) {
            _ if self.disabled => {
                return link
                    .disabled(true)
                    .text_color(theme.muted())
                    .into_any_element();
            }
            (Some(action), _) => (link, Some(action)),
            // The layer opens nothing itself: the system opens the address, in the browser for a web one.
            (None, Some(url)) => (
                link.href(url).open_with(|url, _, _, cx| cx.open_url(url)),
                None,
            ),
            (None, None) => {
                return link
                    .disabled(true)
                    .text_color(theme.muted())
                    .into_any_element();
            }
        };
        let link = link.on_activate({
            #[cfg(feature = "test-support")]
            let trace = id.clone();
            move |event, window, cx| {
                #[cfg(feature = "test-support")]
                crate::test::ControlTrace::activated(&trace, window, cx);
                if let Some(action) = &action {
                    action(event, window, cx);
                }
            }
        });
        let keyboard = focus_visible(&focus, window);
        let link = link
            .cursor_pointer()
            .hover(move |style| style.text_color(theme.ink()).underline())
            .when(keyboard, |link| {
                link.child(focus_ring(Radius::Key, theme.ring()))
            });
        match self.tip {
            Some(tip) => with_tooltip(link, id, tip, Placement::Bottom, keyboard, window, cx)
                .into_any_element(),
            None => link.into_any_element(),
        }
    }
}

/// The focus of the behaviour layer's link `id`, which the link keeps for itself as element state under its own id,
/// where GPUI renders it: inside the link's component, scoped by its type's name. Read from there it is the same handle,
/// which the link's test shows by the ring the keyboard focus draws.
fn link_focus(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window.with_id(type_name::<base::Link>(), |window| {
        window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
    })
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, MouseMoveEvent, PlatformInput, Render, TestAppContext,
        VisualTestContext, div, point, px, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::styled::ThemeStyled as _;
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
                            Link::new("guide")
                                .label("the guide")
                                .tooltip("Opens the guide")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.0 += 1;
                                    cx.notify();
                                })),
                        )
                        .child("first."),
                )
                .child(
                    div().step(Step::Small).child(
                        Link::new("site")
                            .label("example.org")
                            .href("https://example.org"),
                    ),
                )
                .child(Link::new("none").label("Nowhere"))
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

    #[gpui::test]
    fn a_link_tells_its_role_and_the_keyboard_draws_its_ring(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        let (probe, mut window) = test::open(cx, |_, _| Probe::default());
        // What the behaviour layer records of a link: its role, its name and what it answers (#59). The layer's link
        // registers no test observer, so read the tree.
        let line = |window: &mut VisualTestContext, name: &str| {
            let tree = test::a11y_tree(window);
            tree.lines()
                .find(|line| line.contains(&format!("Link \"{name}\"")))
                .unwrap_or_else(|| panic!("no link {name} in\n{tree}"))
                .to_owned()
        };
        assert!(line(&mut window, "the guide").contains("on_action=Click,Focus"));
        // The specimen takes neither a press nor the focus.
        assert_eq!(line(&mut window, "Nowhere").trim(), "Link \"Nowhere\"");
        assert!(window.debug_bounds("focus-ring").is_none());
        // Tab reaches the first link, which draws the ring; Enter follows it.
        window.simulate_keystrokes("tab");
        window.run_until_parked();
        assert!(line(&mut window, "the guide").ends_with("focused"));
        assert!(
            window.debug_bounds("focus-ring").is_some(),
            "the focused link draws the ring"
        );
        window.update(|window, cx| window.press("enter", cx));
        assert_eq!(probe.read_with(&window, |p, _| p.0), 1);
        // Tab goes on to the address, and past the disabled specimen, out of the order, back to the first.
        window.simulate_keystrokes("tab");
        assert!(line(&mut window, "example.org").ends_with("focused"));
        window.simulate_keystrokes("tab");
        assert!(line(&mut window, "the guide").ends_with("focused"));
    }

    /// A link with an action and an address, disabled.
    struct Off(usize);

    impl Render for Off {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap(px(8.))
                .p(px(8.))
                .child(
                    Link::new("off")
                        .label("Off")
                        .href("https://example.org")
                        .disabled(true)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.0 += 1;
                            cx.notify();
                        })),
                )
                .child(Link::new("on").label("On").href("https://example.org"))
        }
    }

    #[gpui::test]
    fn a_disabled_link_is_muted_out_of_the_tab_order_and_deaf(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, mut window) = test::open(cx, |_, _| Off(0));
        window.run_until_parked();
        let tree = test::a11y_tree(&mut window);
        assert!(
            tree.lines().any(|line| line.trim() == "Link \"Off\""),
            "the disabled link answers nothing:\n{tree}"
        );
        let at = window.debug_bounds("off").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert_eq!(probe.read_with(&window, |p, _| p.0), 0);
        window.simulate_keystrokes("tab");
        let tree = test::a11y_tree(&mut window);
        assert!(
            tree.lines()
                .any(|line| line.contains("Link \"On\"") && line.ends_with("focused")),
            "Tab passes the disabled link:\n{tree}"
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

    /// GPUI Kit's shape: words given as its child, named by its address, and a size of text the app sets.
    mod kit_shape {
        use gpui::{
            Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
        };

        use super::super::Link;
        use crate::theme::ActiveTheme as _;

        struct Probe;

        impl Probe {
            fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
                Self
            }
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div().p(px(8.)).size_full().bg(cx.theme().panel()).child(
                    Link::new("docs")
                        .href("https://saseon.xiyo.dev")
                        .text_sm()
                        .child("Documentation"),
                )
            }
        }

        crate::test::states!(Probe::new, (240., 60.), ["docs"]);
    }
}
