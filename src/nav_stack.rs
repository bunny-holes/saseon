//! A navigation stack: pages one over another, one shown at a time, with the way back and forward.
//!
//! The behaviour layer's, as the navigation stacks of the systems' own toolkits are: a [`NavStackState`] holds the views
//! from the root to the current page, and the pages popped off it for [`NavStackState::forward`]; it says what changed
//! with a [`NavStackEvent`]. [`NavStack`] draws it in saseon's way: each page on the ground, a pushed page sliding in
//! from the end over the one before, which steps a little back, and a popped one sliding out again. A change marked
//! [`NavMotion::Immediate`], or any change while the system reduces motion, switches the page at once.
//!
//! ```
//! use saseon::{AppContext as _, Context, Entity, IntoElement, Render, Styled as _, Window};
//! use saseon::nav_stack::{NavStack, NavStackState};
//!
//! struct Pages {
//!     stack: Entity<NavStackState>,
//! }
//!
//! impl Render for Pages {
//!     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
//!         NavStack::new(&self.stack).size_full()
//!     }
//! }
//! # let _ = |cx: &mut saseon::App| Pages { stack: cx.new(|_| NavStackState::new()) };
//! ```

use std::time::Duration;

use gpui::{App, Entity, IntoElement, RenderOnce, StyleRefinement, Styled, Window, relative};
pub use gpui_base::{NavMotion, NavOperation, NavPage, NavStackEvent, NavStackState};
use gpui_base::{motion::PresencePhase, motion::Transition};

use crate::motion::Pace;
use crate::{ActiveTheme as _, StyledExt as _};

/// How long a page takes to slide in or out.
const SLIDE: Duration = Pace::Slide.duration();
/// How far a page steps back while another slides over it, as a share of the width.
const STEP_BACK: f32 = 0.3;

/// The pages of a [`NavStackState`], the current one shown, each on the window's ground. Changes slide, as the
/// [module](self) says, along [`motion::standard`](crate::motion::standard) unless [`Self::transition`] gives
/// another timing.
#[derive(IntoElement)]
pub struct NavStack {
    state: Entity<NavStackState>,
    transition: Transition,
    style: StyleRefinement,
}

impl NavStack {
    /// The stack of `state`.
    pub fn new(state: &Entity<NavStackState>) -> Self {
        Self {
            state: state.clone(),
            transition: Transition::new(SLIDE).ease(crate::motion::standard),
            style: StyleRefinement::default(),
        }
    }

    /// The timing every animated push, pop and replace runs under.
    #[must_use]
    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = transition;
        self
    }
}

impl Styled for NavStack {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Where `page` stands across the stack while a change runs, as a share of its width: the page on top comes in from
/// (or goes out to) the end, the page under it steps back toward the start.
fn offset(page: &NavPage) -> f32 {
    let Some(operation) = page.operation() else {
        return 0.;
    };
    let away = 1. - page.progress();
    let leaving = matches!(page.phase(), PresencePhase::Exiting | PresencePhase::Absent);
    // A popped page is on top as it leaves; a pushed or swapped one as it comes.
    let on_top = match operation {
        NavOperation::Pop => leaving,
        _ => !leaving,
    };
    if on_top { away } else { -STEP_BACK * away }
}

impl RenderOnce for NavStack {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let ground = cx.theme().ground();
        gpui_base::NavStack::new(&self.state)
            .transition(self.transition)
            .item(move |page, _, _| {
                let shift = offset(&page);
                page.left(relative(shift))
                    .right(relative(-shift))
                    .bg(ground)
                    .into_any_element()
            })
            .overflow_hidden()
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{
        AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
        Render, SharedString, Styled as _, Window, div, px,
    };

    use super::{NavMotion, NavStack, NavStackState};
    use crate::{ActiveTheme as _, styled::ThemeStyled as _, text::Step};

    struct Page(SharedString);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let name = self.0.clone();
            div()
                .debug_selector(move || format!("page-{name}"))
                .size_full()
                .p(px(12.))
                .step(Step::Title)
                .text_color(cx.theme().ink())
                .child(self.0.clone())
        }
    }

    struct Host {
        stack: Entity<NavStackState>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .debug_selector(|| "stack".into())
                .size_full()
                .child(NavStack::new(&self.stack).size_full())
        }
    }

    fn host(pages: &[&'static str], cx: &mut Context<Host>) -> Host {
        let stack = cx.new(|_| NavStackState::new());
        for name in pages {
            let page = cx.new(|_| Page((*name).into()));
            stack.update(cx, |stack, cx| stack.push(page, NavMotion::Immediate, cx));
        }
        Host { stack }
    }

    crate::test::states!(
        |_, cx| host(&["Settings", "Network"], cx),
        (240., 120.),
        ["stack", "page-Settings", "page-Network"]
    );

    /// Lets `time` pass and draws the frame then, as the next frame of a running app would be.
    fn later(window: &mut gpui::VisualTestContext, time: Duration) {
        window.executor().advance_clock(time);
        window.update(|window, _| window.refresh());
        window.run_until_parked();
    }

    /// Half way through a push the new page is half way in from the end and the one under it a little back; half way
    /// through the pop that follows, the same; at the end only the page on top is drawn.
    #[gpui::test]
    fn a_push_slides_in_and_a_pop_slides_out(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::ThemeMode::Light,
            ));
        });
        let (host, mut window) = crate::test::open(cx, |_, cx| host(&["Settings"], cx));
        window.simulate_resize(gpui::size(px(240.), px(120.)));
        window.run_until_parked();
        let stack = host.read_with(&window, |host, _| host.stack.clone());
        let network = window.update(|_, cx| cx.new(|_| Page("Network".into())));
        window.update(|_, cx| {
            stack.update(cx, |stack, cx| stack.push(network, NavMotion::Animated, cx));
        });
        window.run_until_parked();
        later(&mut window, super::SLIDE / 2);
        let coming = window
            .debug_bounds("page-Network")
            .expect("the new page is drawn");
        let under = window
            .debug_bounds("page-Settings")
            .expect("the page under it is drawn");
        assert!(
            coming.origin.x > px(0.) && coming.origin.x < px(240.),
            "{coming:?}"
        );
        assert!(
            under.origin.x < px(0.) && under.origin.x > px(-240. * super::STEP_BACK),
            "{under:?}"
        );

        later(&mut window, super::SLIDE);
        assert_eq!(
            window
                .debug_bounds("page-Network")
                .map(|bounds| bounds.origin.x),
            Some(px(0.))
        );
        assert!(window.debug_bounds("page-Settings").is_none());

        window.update(|_, cx| {
            stack.update(cx, |stack, cx| stack.pop(NavMotion::Animated, cx));
        });
        window.run_until_parked();
        later(&mut window, super::SLIDE / 2);
        let going = window
            .debug_bounds("page-Network")
            .expect("the popped page is drawn");
        let back = window
            .debug_bounds("page-Settings")
            .expect("the page under it is drawn");
        assert!(going.origin.x > px(0.), "{going:?}");
        assert!(back.origin.x < px(0.), "{back:?}");
        later(&mut window, Duration::from_secs(1));
        assert!(window.debug_bounds("page-Network").is_none());
        assert_eq!(
            window
                .debug_bounds("page-Settings")
                .map(|bounds| bounds.origin.x),
            Some(px(0.))
        );
    }
}
