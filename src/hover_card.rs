//! A box about something that shows while the pointer rests on it.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Anchor, AnyElement, App, Context, ElementId, IntoElement, ParentElement as _, RenderOnce,
    Styled as _, Window, div, prelude::FluentBuilder as _,
};
use gpui_base as base;

use crate::popover::floating;
use crate::space::Space;
use crate::styled::{StyledExt as _, ThemeStyled as _};
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Tone, floats, making_floating};

type Content =
    Box<dyn FnOnce(&mut HoverCardState, &mut Window, &mut Context<HoverCardState>) -> AnyElement>;

/// What hears the box open and close.
type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// GPUI Kit's `HoverCard` in saseon's lines, on the behaviour layer's: a box about its trigger, such as a person's
/// details beside their name, that opens after the pointer rests on the trigger ([`Self::open_delay`], 0.6s) and goes
/// a little after it leaves both ([`Self::close_delay`], 0.3s); on a touch screen a tap opens it. It stands over the
/// trigger at [`Self::anchor`] unless told, drawn as a popover's box unless [`Self::appearance`] is off. It is for
/// what the pointer can do without: what it says must be reachable another way.
///
/// ```
/// use saseon::{IntoElement, ParentElement as _, div};
/// use saseon::hover_card::HoverCard;
///
/// # fn view() -> impl IntoElement {
/// HoverCard::new("author").trigger(div().child("@ada")).content(|_, _, _| div().child("Ada Lovelace"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct HoverCard {
    id: ElementId,
    anchor: Option<Anchor>,
    trigger: Option<AnyElement>,
    content: Option<Content>,
    open_delay: Option<Duration>,
    close_delay: Option<Duration>,
    appearance: bool,
    on_open_change: Option<OpenChange>,
    style: gpui::StyleRefinement,
    children: Vec<AnyElement>,
}

impl HoverCard {
    /// A hover card with a stable id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            anchor: None,
            trigger: None,
            content: None,
            open_delay: None,
            close_delay: None,
            appearance: true,
            on_open_change: None,
            style: gpui::StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// The corner of the box that stands at the trigger.
    #[must_use]
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = Some(anchor);
        self
    }

    /// What the pointer rests on.
    #[must_use]
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// What the box holds, made each time it is drawn open.
    #[must_use]
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&mut HoverCardState, &mut Window, &mut Context<HoverCardState>) -> E
        + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |state, window, cx| {
            content(state, window, cx).into_any_element()
        }));
        self
    }

    /// How long the pointer rests before it opens.
    #[must_use]
    pub fn open_delay(mut self, delay: Duration) -> Self {
        self.open_delay = Some(delay);
        self
    }

    /// How long after the pointer leaves it goes.
    #[must_use]
    pub fn close_delay(mut self, delay: Duration) -> Self {
        self.close_delay = Some(delay);
        self
    }

    /// Whether the box is drawn, as it is unless told.
    #[must_use]
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    /// Run `change` with whether it is open, when it opens or closes.
    #[must_use]
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }
}

/// As GPUI Kit's, what it holds is drawn in the card, after what [`HoverCard::content`] makes.
impl gpui::ParentElement for HoverCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// As GPUI Kit's, what the app styles is laid over the card's inside: a width, or the room round what it holds.
impl gpui::Styled for HoverCard {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for HoverCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let appearance = self.appearance;
        let content = self.content;
        let style = self.style;
        let children = self.children;
        base::HoverCard::new(self.id.clone())
            .when_some(self.anchor, base::HoverCard::anchor)
            .when_some(self.open_delay, base::HoverCard::open_delay)
            .when_some(self.close_delay, base::HoverCard::close_delay)
            .when_some(self.trigger, base::HoverCard::trigger)
            .when_some(self.on_open_change, |card, change| {
                card.on_open_change(move |open, window, cx| change(open, window, cx))
            })
            .content(move |state, window, cx| {
                use gpui::InteractiveElement as _;
                let made = making_floating(cx, |cx| {
                    let inner = content.map(|content| content(state, window, cx));
                    let theme = *cx.theme();
                    let surface = div();
                    if appearance {
                        surface.child(
                            floating(&theme, cx).child(
                                div()
                                    .relative()
                                    .pad(Space::Inset)
                                    .step(Step::Body)
                                    .tone(Tone::Ink, &theme)
                                    .refine_style(&style)
                                    .children(inner)
                                    .children(children),
                            ),
                        )
                    } else {
                        surface
                            .refine_style(&style)
                            .children(inner)
                            .children(children)
                    }
                });
                div().id("hover-card").child(floats(made))
            })
    }
}

/// The behaviour layer's own, at the names GPUI Kit's `hover_card` gives them.
pub use gpui_base::HoverCardState;

#[cfg(test)]
mod tests {
    use gpui::{InteractiveElement as _, Modifiers, Render, TestAppContext, px};

    use super::*;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(80.))
                .size_full()
                .flex()
                .items_start()
                .bg(cx.theme().ground())
                .text_color(cx.theme().ink())
                .child(
                    HoverCard::new("author")
                        .anchor(Anchor::TopLeft)
                        .trigger(div().debug_selector(|| "handle".to_owned()).child("@ada"))
                        .content(|_, _, _| {
                            div()
                                .debug_selector(|| "card-words".to_owned())
                                .child("Ada Lovelace, who wrote the first program.")
                        }),
                )
        }
    }

    crate::test::states!(|_, _| Probe, (360., 200.), ["handle", "card-words"]);

    #[gpui::test]
    fn it_opens_after_the_pointer_rests(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (_, mut window) = crate::test::open(cx, |_, _| Probe);
        let handle = window.debug_bounds("handle").expect("drawn").center();
        window.simulate_mouse_move(handle, None, Modifiers::none());
        window.executor().advance_clock(Duration::from_secs(1));
        window.run_until_parked();
        insta::assert_snapshot!(
            "open",
            format!(
                "{}\n{}",
                crate::test::a11y_tree(&mut window),
                crate::test::boxes(&mut window, &["handle", "card-words"])
            )
        );
    }
}
