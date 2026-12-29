//! What state a thing is in, at a glance: a ring of its own shape for each state, and its word.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::a11y::static_text;
use crate::draw::{NewRing, WaitingRing, empty_ring, failed_ring, live_ring, offline_ring};
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Theme, Tone};
use crate::{Sizable, component::Size};

/// The state a [`Lamp`] shows. Each has a ring of its own shape, so no two are told apart by colour alone.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum LampState {
    /// It is there and works: a ring with a dot in it.
    On,
    /// It waits for an answer: a ring whose dot goes round it.
    Waiting,
    /// It is not there now: a dashed ring, muted.
    Away,
    /// It has just been found: a ring that sweeps out from a smaller one, in the accent.
    New,
    /// It failed: a ring with a cross in it, in the error colour.
    Failed,
    /// It is switched off or set aside: a small bare ring, muted.
    Off,
}

impl LampState {
    /// Every state.
    pub const ALL: [Self; 6] = [
        Self::On,
        Self::Waiting,
        Self::Away,
        Self::New,
        Self::Failed,
        Self::Off,
    ];

    /// The ring, `size` pixels square, on what `theme` draws.
    fn ring(self, size: f32, theme: &Theme) -> AnyElement {
        match self {
            Self::On => live_ring(size, theme.ink()).into_any_element(),
            Self::Waiting => WaitingRing::new(size, theme.ink()).into_any_element(),
            Self::Away => offline_ring(size, theme.muted()).into_any_element(),
            Self::New => NewRing::new(size, theme.signal()).into_any_element(),
            Self::Failed => failed_ring(size, theme.tone(Tone::Error)).into_any_element(),
            Self::Off => empty_ring(size, theme.muted()).into_any_element(),
        }
    }

    /// The colour of the word: what is not there steps back. The error colour is the ring's alone, since as small text it
    /// does not stand out enough on the page.
    const fn tone(self) -> Tone {
        match self {
            Self::On | Self::Waiting | Self::New | Self::Failed => Tone::Ink,
            Self::Away | Self::Off => Tone::Muted,
        }
    }
}

/// The state of a thing: a ring, and the word that says it, which assistive technology reads. In a narrow place the ring
/// stands alone ([`Self::ring_only`]) and the word is only read.
///
/// It is [`Sizable`]: the ring is 12, 16 (the default) or 20px across, its word at [`Step::Small`] or [`Step::Body`]. A
/// word longer than its place takes another line, and the ring stays beside the first.
///
/// ```
/// use saseon::IntoElement;
/// use saseon::lamp::{Lamp, LampState};
///
/// # fn view() -> impl IntoElement {
/// Lamp::new("link", LampState::On, "Connected")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Lamp {
    id: ElementId,
    state: LampState,
    word: SharedString,
    ring_only: bool,
    size: Size,
}

impl Lamp {
    /// A lamp in `state`, which `word` says in the app's language.
    pub fn new(id: impl Into<ElementId>, state: LampState, word: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            state,
            word: word.into(),
            ring_only: false,
            size: Size::Medium,
        }
    }

    /// Draw the ring alone, where what stands around it leaves no room for the word.
    #[must_use]
    pub fn ring_only(mut self) -> Self {
        self.ring_only = true;
        self
    }
}

impl Sizable for Lamp {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Lamp {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (ring, step) = match self.size {
            Size::XSmall | Size::Small => (12., Step::Small),
            Size::Medium | Size::Size(_) => (16., Step::Body),
            Size::Large => (20., Step::Body),
        };
        let style = crate::styles::StyleSheet::current(cx).instruments;
        let step = style.lamp.unwrap_or(step);
        static_text(
            self.id,
            self.word.clone(),
            div()
                .flex()
                .flex_none()
                .items_start()
                .gap_by(style.lamp_gap.unwrap_or(Space::Near))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        // Beside the first line of the word, which may take more than one.
                        .when(!self.ring_only, |ring| ring.min_h(px(step.line_height())))
                        .child(self.state.ring(ring, &theme)),
                )
                .when(!self.ring_only, |lamp| {
                    lamp.child(
                        div()
                            .min_w_0()
                            .step(step)
                            .tone(self.state.tone(), &theme)
                            .child(self.word),
                    )
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, InteractiveElement as _, Render, TestAppContext};

    use super::*;
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// Every state with its word, and as a ring alone; and the three sizes.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            let row = || div().flex().items_center().gap(px(16.));
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(8.))
                .size_full()
                .bg(theme.panel())
                .child(row().children(
                    LampState::ALL.map(|state| Lamp::new(word(state), state, word(state))),
                ))
                .child(row().children(LampState::ALL.map(|state| {
                    Lamp::new(("ring", state as usize), state, word(state)).ring_only()
                })))
                .child(
                    row().children(
                        [Size::Small, Size::Medium, Size::Large]
                            .into_iter()
                            .enumerate()
                            .map(|(at, size)| {
                                Lamp::new(("size", at), LampState::On, "On").with_size(size)
                            }),
                    ),
                )
        }
    }

    fn word(state: LampState) -> &'static str {
        match state {
            LampState::On => "Connected",
            LampState::Waiting => "Waiting",
            LampState::Away => "Offline",
            LampState::New => "Found",
            LampState::Failed => "Failed",
            LampState::Off => "Off",
        }
    }

    crate::test::states!(|_, _| Probe, (620., 110.), []);

    /// A lamp in a place narrower than its word.
    struct Narrow;

    impl Render for Narrow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(120.))
                .child(div().debug_selector(|| "lamp".into()).child(Lamp::new(
                    "lamp",
                    LampState::Failed,
                    "No way to the network",
                )))
        }
    }

    #[gpui::test]
    fn a_word_too_long_for_its_place_takes_another_line(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, mut window) = crate::test::open(cx, |_, _| Narrow);
        window.run_until_parked();
        let lamp = window.debug_bounds("lamp").expect("it is drawn");
        assert_eq!(lamp.size.height, px(2. * Step::Body.line_height()));
    }
}
