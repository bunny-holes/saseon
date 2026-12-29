//! A button that runs only once it has been held down for a time, and the ring that stands in for the pointer over it
//! and fills while it is held. [`Button::on_hold`](super::Button::on_hold) makes one.
//!
//! The pointer, a finger or Space and Return on the focused button hold it; letting go, the pointer or the finger
//! leaving it, the focus leaving it while the keys hold it, the window going to the back or the button going disabled
//! end the hold before its time, and nothing runs. GPUI has no hidden pointer, so the arrow stays under the ring.

use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnchoredPositionMode, Animation, AnimationExt as _, AnyElement, App, Context, ElementId,
    Entity, HitboxBehavior, InteractiveElement, IntoElement, Keystroke, LongPressEvent,
    MouseButton, MouseExitEvent, MouseMoveEvent, ParentElement, PathBuilder, Pixels, Point,
    RenderOnce, SharedString, Styled as _, Subscription, Task, TouchPhase, Window, anchored,
    canvas, deferred, div, point, px,
};
use web_time::Instant;

use crate::draw::{Stroke, circle};
use crate::motion::{self, Pace};
use crate::theme::{ActiveTheme as _, Theme, floats};

/// The ring's box; its circles all share the middle.
const SIZE: f32 = 48.;
const RADIUS: f32 = 19.;
/// The line round the ring, and the thicker arc that fills it.
const LINE: f32 = Stroke::Line.px();
const ARC_LINE: f32 = Stroke::Bar.px();
const DOT: f32 = 2.5;

/// How long the button says to keep holding after a hold ended early.
const HINT_FOR: Duration = Duration::from_millis(1600);
/// The icon's swing while it does: twice to each side and home.
const SWING: Duration = Duration::from_millis(720);
const SWINGS: f32 = 2.;
const SWING_REACH: f32 = 3.;

/// What a hold button runs once it has been held for its time, or when a hold ended before it.
pub(super) type Action = Rc<dyn Fn(&(), &mut Window, &mut App)>;

/// What holds the button down.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum By {
    /// The pointer's main button, on the button.
    Pointer,
    /// A finger, once the system takes the touch for a long press.
    Finger,
    /// Space or Return, while the button has the focus.
    Keys,
}

/// A hold under way: what holds it, since when and for how long it is to be held.
#[derive(Clone, Copy)]
struct Held {
    by: By,
    since: Instant,
    time: Duration,
}

impl Held {
    /// How much of the hold time has gone at `now`, from 0 to 1.
    fn share(self, now: Instant) -> f32 {
        if self.time.is_zero() {
            return 1.;
        }
        (now.saturating_duration_since(self.since).as_secs_f32() / self.time.as_secs_f32())
            .clamp(0., 1.)
    }
}

/// The pointer let go early: how full the ring was, and which hold it was, so the ring empties anew each time.
#[derive(Clone, Copy)]
struct LettingGo {
    filled: f32,
    number: u64,
}

/// A hold button's own state, kept across frames by its id.
pub(super) struct Hold {
    held: Option<Held>,
    /// Runs the button's action once the hold time has gone; dropping it ends the hold before then.
    timer: Option<Task<()>>,
    /// Where the pointer or the finger is on the button, in the window: the ring stands there.
    pointer: Option<Point<Pixels>>,
    letting_go: Option<LettingGo>,
    /// The holds that ended early so far.
    short: u64,
    /// The last hold that ended early, while the button says so, and what ends that.
    hint: Option<(u64, Task<()>)>,
    /// A window that goes to the back ends a hold: the key that holds it is let go elsewhere.
    _activation: Subscription,
}

impl Hold {
    /// The state of the hold button `id` in `window`.
    pub(super) fn of(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state(
            ElementId::Name(format!("{id}-hold").into()),
            cx,
            |window, cx| Self {
                held: None,
                timer: None,
                pointer: None,
                letting_go: None,
                short: 0,
                hint: None,
                _activation: cx.observe_window_activation(window, |hold: &mut Self, window, cx| {
                    if !window.is_window_active() && (hold.held.is_some() || hold.pointer.is_some())
                    {
                        hold.end();
                        hold.pointer = None;
                        cx.notify();
                    }
                }),
            },
        )
    }

    /// Ends the hold under way before its time, with no ring emptying.
    fn end(&mut self) {
        self.held = None;
        self.timer = None;
        self.letting_go = None;
    }

    /// The hold was let go early: the button says so for a while.
    fn hint(&mut self, cx: &mut Context<Self>) {
        self.short += 1;
        let timer = cx.background_executor().timer(HINT_FOR);
        let over = cx.spawn(async move |hold, cx| {
            timer.await;
            // The button may be gone by then.
            let _ = hold.update(cx, |hold, cx| {
                // This runs in the hint's own task, which ends with it.
                if let Some((_, task)) = hold.hint.take() {
                    task.detach();
                }
                cx.notify();
            });
        });
        self.hint = Some((self.short, over));
    }
}

/// The hold that ended early, by its number, while the button is to say so.
pub(super) fn hinting(state: &Entity<Hold>, cx: &App) -> Option<u64> {
    state.read(cx).hint.as_ref().map(|(number, _)| *number)
}

/// How far the icon is from its place `progress` of the way through its swings, in pixels, left below zero: to the left,
/// to the right and home, each stretch easing in and out.
fn swing(progress: f32) -> f32 {
    if progress >= 1. {
        return 0.;
    }
    let along = (progress * SWINGS).fract();
    let (from, to, starts, ends) = if along < 0.25 {
        (0., -SWING_REACH, 0., 0.25)
    } else if along < 0.75 {
        (-SWING_REACH, SWING_REACH, 0.25, 0.75)
    } else {
        (SWING_REACH, 0., 0.75, 1.)
    };
    from + (to - from) * motion::ease_in_out((along - starts) / (ends - starts))
}

/// `icon` swinging, after the hold `number` ended early.
pub(super) fn swinging(icon: gpui::Stateful<gpui::Svg>, number: u64) -> AnyElement {
    icon.relative()
        .with_animation(
            ElementId::NamedInteger("hold-swing".into(), number),
            Animation::new(SWING),
            |icon, progress| icon.left(px(swing(progress))),
        )
        .into_any_element()
}

/// Ends the hold under way when it cannot go on: the button went disabled, or the focus left it while the keys held it.
/// Called as the button draws, before it reads the hold; `ended_early` hears of the second once it is drawn.
pub(super) fn settle(
    state: &Entity<Hold>,
    enabled: bool,
    focused: bool,
    ended_early: Option<&Action>,
    window: &Window,
    cx: &mut App,
) {
    let left = state.update(cx, |hold, cx| {
        let left = enabled && !focused && hold.held.is_some_and(|held| held.by == By::Keys);
        if left {
            hold.end();
            hold.hint(cx);
        }
        if !enabled {
            hold.end();
            hold.hint = None;
            hold.pointer = None;
        }
        left
    });
    if left && let Some(ended_early) = ended_early.cloned() {
        window.defer(cx, move |window, cx| ended_early(&(), window, cx));
    }
}

/// The hold under way, if one is: what holds it, and how far it has come at the clock's now, from 0 to 1.
pub(super) fn under_way(state: &Entity<Hold>, cx: &App) -> Option<(By, f32)> {
    let now = cx.background_executor().now();
    state.read(cx).held.map(|held| (held.by, held.share(now)))
}

/// Whether `keystroke` holds the button: Space or Return, with no modifier, as they press any button.
fn holds(keystroke: &Keystroke) -> bool {
    matches!(keystroke.key.as_str(), "space" | "enter") && !keystroke.modifiers.modified()
}

/// Puts on `host`, the button, what holds it and lets it go: the pointer's main button, Space and Return, a finger's long
/// press, and the pointer or the finger moving off it. `action` runs once it has been held for `time`, and
/// `ended_early` when a hold ended before that; `name` is the button's id, as a test reads what it ran.
pub(super) fn listen<E: InteractiveElement + ParentElement>(
    host: E,
    state: &Entity<Hold>,
    time: Duration,
    action: Action,
    ended_early: Option<Action>,
    name: SharedString,
) -> E {
    let ended = Rc::new(move |early: bool, window: &mut Window, cx: &mut App| {
        if early && let Some(ended_early) = &ended_early {
            ended_early(&(), window, cx);
        }
    });
    let press = Rc::new({
        let state = state.clone();
        move |by: By, at: Option<Point<Pixels>>, window: &mut Window, cx: &mut App| {
            start(
                &state,
                by,
                at,
                time,
                action.clone(),
                name.clone(),
                window,
                cx,
            );
        }
    });
    let state = state.clone();
    host.on_mouse_down(MouseButton::Left, {
        let press = press.clone();
        move |event, window, cx| press(By::Pointer, Some(event.position), window, cx)
    })
    .on_mouse_up(MouseButton::Left, {
        let (state, ended) = (state.clone(), ended.clone());
        move |_, window, cx| ended(let_go(&state, cx), window, cx)
    })
    .on_key_down({
        let press = press.clone();
        move |event, window, cx| {
            if holds(&event.keystroke) {
                cx.stop_propagation();
                // A key held down repeats; only its first press starts a hold.
                if !event.is_held {
                    press(By::Keys, None, window, cx);
                }
            }
        }
    })
    .on_key_up({
        let (state, ended) = (state.clone(), ended.clone());
        move |event, window, cx| {
            if holds(&event.keystroke) {
                cx.stop_propagation();
                ended(let_go(&state, cx), window, cx);
            }
        }
    })
    // The pointer leaving and a finger's long press reach no listener of an element's own, so the window's are
    // put on over the button's box.
    .child(
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                window.on_mouse_event({
                    let (state, hitbox, ended) = (state.clone(), hitbox.clone(), ended.clone());
                    move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase.bubble() {
                            if hitbox.is_hovered(window) {
                                rest_at(&state, event.position, cx);
                            } else {
                                ended(leave(&state, cx), window, cx);
                            }
                        }
                    }
                });
                window.on_mouse_event({
                    let (state, ended) = (state.clone(), ended.clone());
                    move |_: &MouseExitEvent, phase, window, cx| {
                        if phase.bubble() {
                            ended(leave(&state, cx), window, cx);
                        }
                    }
                });
                window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
                    if !phase.bubble() {
                        return;
                    }
                    let by_finger = state
                        .read(cx)
                        .held
                        .is_some_and(|held| held.by == By::Finger);
                    match event.phase {
                        TouchPhase::Started => {
                            if !window.default_prevented() && hitbox.is_hovered(window) {
                                // Claims the touch, so it is no other part's long press.
                                window.prevent_default();
                                cx.stop_propagation();
                                press(By::Finger, Some(event.start_position), window, cx);
                            }
                        }
                        TouchPhase::Moved if by_finger => {
                            if hitbox.is_hovered(window) {
                                rest_at(&state, event.position, cx);
                            } else {
                                ended(leave(&state, cx), window, cx);
                            }
                        }
                        // The finger's ring goes with it, at once.
                        TouchPhase::Ended | TouchPhase::Cancelled if by_finger => {
                            let early = let_go(&state, cx);
                            state.update(cx, |hold, cx| {
                                hold.pointer = None;
                                cx.notify();
                            });
                            ended(early, window, cx);
                        }
                        TouchPhase::Moved | TouchPhase::Ended | TouchPhase::Cancelled => {}
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// Starts a hold, unless one is under way: `action` runs once `time` has gone, unless the hold ends first.
#[expect(
    clippy::too_many_arguments,
    reason = "what a press is, and what it holds, as one call"
)]
fn start(
    state: &Entity<Hold>,
    by: By,
    at: Option<Point<Pixels>>,
    time: Duration,
    action: Action,
    name: SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let started = state.update(cx, |hold, cx| {
        if hold.held.is_some() {
            return false;
        }
        hold.held = Some(Held {
            by,
            since: cx.background_executor().now(),
            time,
        });
        hold.letting_go = None;
        hold.hint = None;
        if at.is_some() {
            hold.pointer = at;
        }
        cx.notify();
        true
    });
    if !started {
        return;
    }
    let timer = window.spawn(cx, {
        let state = state.clone();
        async move |cx| {
            cx.background_executor().timer(time).await;
            cx.update(|window, cx| done(&state, &action, &name, window, cx))
                .ok();
        }
    });
    state.update(cx, |hold, _| hold.timer = Some(timer));
}

/// The hold has gone on for its time: the action runs, and the ring goes until the pointer moves again.
fn done(
    state: &Entity<Hold>,
    action: &Action,
    name: &SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    let held = state.update(cx, |hold, cx| {
        // This runs in the timer's own task, which ends with it.
        if let Some(timer) = hold.timer.take() {
            timer.detach();
        }
        hold.pointer = None;
        hold.letting_go = None;
        cx.notify();
        hold.held.take().is_some()
    });
    if !held {
        return;
    }
    #[cfg(feature = "test-support")]
    crate::test::ControlTrace::activated(name, window, cx);
    #[cfg(not(feature = "test-support"))]
    let _ = name;
    action(&(), window, cx);
}

/// The press ended before its time, and nothing runs. Under the pointer the ring empties; the keys' ring, on the button,
/// goes at once. A press with nothing held, after the hold was done, is no early end: whether it was one comes back.
fn let_go(state: &Entity<Hold>, cx: &mut App) -> bool {
    let now = cx.background_executor().now();
    state.update(cx, |hold, cx| {
        let Some(held) = hold.held.take() else {
            return false;
        };
        hold.timer = None;
        hold.hint(cx);
        hold.letting_go = (held.by == By::Pointer).then_some(LettingGo {
            filled: held.share(now),
            number: hold.short,
        });
        cx.notify();
        true
    })
}

/// The pointer or the finger is at `at` on the button.
fn rest_at(state: &Entity<Hold>, at: Point<Pixels>, cx: &mut App) {
    state.update(cx, |hold, cx| {
        if hold.pointer != Some(at) {
            hold.pointer = Some(at);
            cx.notify();
        }
    });
}

/// The pointer or the finger left the button: its ring goes, and so does a hold it made. Whether it ended one comes back.
fn leave(state: &Entity<Hold>, cx: &mut App) -> bool {
    state.update(cx, |hold, cx| {
        let ends = hold.held.is_some_and(|held| held.by != By::Keys);
        if hold.pointer.is_none() && !ends {
            return false;
        }
        hold.pointer = None;
        if ends {
            hold.end();
            hold.hint(cx);
        }
        cx.notify();
        ends
    })
}

/// What `draw` makes of how far the hold on the button `id` has come, from 0 to 1, and how opaque that is to be: it goes
/// up with the time held, or is whole at once under reduced motion, and after the pointer lets go early it goes back and
/// fades. While a hold is under way the window is drawn every frame.
fn filling<E: IntoElement + 'static>(
    state: &Entity<Hold>,
    id: &ElementId,
    window: &mut Window,
    cx: &App,
    draw: impl Fn(f32, f32) -> E + 'static,
) -> AnyElement {
    let current = state.read(cx);
    match (current.held, current.letting_go) {
        (Some(held), _) => {
            window.request_animation_frame();
            let share = if cx.reduce_motion() {
                1.
            } else {
                held.share(cx.background_executor().now())
            };
            draw(share, 1.).into_any_element()
        }
        (None, Some(LettingGo { filled, number })) => div()
            .child(draw(filled, 1.))
            .with_animation(
                ElementId::NamedInteger(format!("{id}-let-go").into(), number),
                Animation::new(Pace::Answer.duration()).with_easing(motion::ease_out),
                move |_, progress| div().child(draw(filled * (1. - progress), 1. - progress)),
            )
            .into_any_element(),
        (None, None) => draw(0., 1.).into_any_element(),
    }
}

/// The ring of the round button `id`, `side` across, as a hold fills it: a mark at its top, where it starts, and an arc
/// on the button's own line.
pub(super) fn dial(
    state: &Entity<Hold>,
    id: &ElementId,
    side: f32,
    theme: &Theme,
    window: &mut Window,
    cx: &App,
) -> AnyElement {
    let (mark, arc_color) = (theme.ink(), theme.accent());
    let radius = (side - LINE) / 2.;
    filling(state, id, window, cx, move |share, opacity| {
        canvas(
            |_, _, _| (),
            move |bounds, (), window: &mut Window, _: &mut App| {
                let middle = bounds.center();
                let mut top = PathBuilder::stroke(px(LINE));
                top.move_to(point(middle.x, middle.y - px(radius + MARK)));
                top.line_to(point(middle.x, middle.y - px(radius - MARK)));
                if let Ok(path) = top.build() {
                    window.paint_path(path, mark);
                }
                if let Some(path) = arc(middle, radius, share) {
                    window.paint_path(path, arc_color.opacity(opacity));
                }
            },
        )
        // Over the button's border, which its children stand inside of.
        .absolute()
        .top(px(-LINE))
        .left(px(-LINE))
        .size(px(side))
    })
}

/// How far the mark at the top of a dial goes to each side of its line.
const MARK: f32 = 3.;

/// The ring to put on the button `id`, if it shows: in the middle of the button while the keys hold it, at the pointer
/// or the finger while either is on the button, empty until it is held. It fills with the time held, or at once under
/// reduced motion. While a hold is under way the window is drawn every frame, for the ring and for what assistive
/// technology reads of it.
pub(super) fn ring(
    state: &Entity<Hold>,
    id: &ElementId,
    window: &mut Window,
    cx: &App,
) -> Option<AnyElement> {
    let current = state.read(cx);
    let selector: SharedString = format!("{id}-ring").into();
    let ring = filling(state, id, window, cx, move |share, opacity| {
        Ring::new(selector.clone(), share).arc_opacity(opacity)
    });
    let ring = floats(ring);
    if current.held.is_some_and(|held| held.by == By::Keys) {
        return Some(
            deferred(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(ring),
            )
            .into_any_element(),
        );
    }
    let at = current.pointer?;
    let half = px(SIZE / 2.);
    Some(
        deferred(
            anchored()
                .position_mode(AnchoredPositionMode::Window)
                .snap_to_window()
                .position(at - point(half, half))
                .child(ring),
        )
        .into_any_element(),
    )
}

/// The ring that stands in for the pointer over a hold button: a circle of the panel, an ink line round it and a dot of
/// ink in its middle, and an arc of the accent that fills it clockwise from the top while the button is held. Assistive
/// technology does not meet it: the button tells how far the hold has come.
///
/// The circle is the panel whole, so the arc stands on the panel wherever the ring is, 3:1 as the theme's pairs hold it.
#[derive(IntoElement)]
struct Ring {
    selector: SharedString,
    held: f32,
    arc_opacity: f32,
}

impl Ring {
    /// `held` is how much of the hold time has gone, from 0 to 1: the share of the ring the arc covers.
    fn new(selector: SharedString, held: f32) -> Self {
        Self {
            selector,
            held,
            arc_opacity: 1.,
        }
    }

    /// How opaque the arc is, from 0 to 1: it fades as it empties after the pointer lets go early.
    fn arc_opacity(mut self, opacity: f32) -> Self {
        self.arc_opacity = opacity;
        self
    }
}

impl RenderOnce for Ring {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            selector,
            held,
            arc_opacity,
        } = self;
        div()
            .debug_selector(move || selector.to_string())
            .size(px(SIZE))
            .flex_none()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let middle = bounds.center();
                        let paths = [
                            (circle(middle, RADIUS, PathBuilder::fill()), theme.panel()),
                            (
                                circle(middle, RADIUS, PathBuilder::stroke(px(LINE))),
                                theme.ink(),
                            ),
                            (
                                arc(middle, RADIUS, held),
                                theme.accent().opacity(arc_opacity),
                            ),
                            (circle(middle, DOT, PathBuilder::fill()), theme.ink()),
                        ];
                        for (path, color) in paths {
                            if let Some(path) = path {
                                window.paint_path(path, color);
                            }
                        }
                    },
                )
                .size_full(),
            )
    }
}

/// Where the arc of `held` ends on the ring of `radius` round `center`: the top at 0, the right at a quarter, the bottom
/// at half.
fn arc_end(center: Point<Pixels>, radius: f32, held: f32) -> Point<Pixels> {
    let angle = TAU * held;
    point(
        center.x + px(radius * angle.sin()),
        center.y - px(radius * angle.cos()),
    )
}

/// The accent arc: `held` of the ring, clockwise from the top. None before the hold starts, the whole ring once it is
/// done.
fn arc(center: Point<Pixels>, radius: f32, held: f32) -> Option<gpui::Path> {
    if held <= 0. {
        return None;
    }
    let line = PathBuilder::stroke(px(ARC_LINE));
    if held >= 1. {
        return circle(center, radius, line);
    }
    let mut builder = line;
    builder.move_to(point(center.x, center.y - px(radius)));
    builder.arc_to(
        point(px(radius), px(radius)),
        px(0.),
        held > 0.5,
        true,
        arc_end(center, radius, held),
    );
    builder.build().ok()
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, KeyDownEvent, KeyUpEvent, Modifiers, MouseDownEvent, MouseUpEvent,
        PlatformInput, Render, TestAppContext, VisualTestContext, prelude::FluentBuilder as _,
        size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::button::{Button, ButtonVariants as _};
    use crate::icon::IconName;
    use crate::test::{self, SceneTest, TestWindowExt};
    use crate::theme::{Scheme, Theme, ThemeMode};
    use crate::{Disableable as _, Sizable as _};

    /// How long the probe's buttons are held.
    const HOLD: Duration = Duration::from_millis(800);

    /// A button held to stop, a small one held to forget, and a button pressed.
    #[derive(Default)]
    struct Probe {
        stopped: usize,
        forgotten: usize,
        /// How many holds on the first button ended early.
        short: usize,
        /// Whether the first button says so.
        hints: bool,
        disabled: bool,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(24.))
                .p(px(24.))
                .child(
                    Button::new("stop")
                        .label("Stop")
                        .icon(IconName::Power)
                        .primary()
                        .tooltip("Hold to stop")
                        .disabled(self.disabled)
                        .when(self.hints, |button| button.hold_hint("Keep holding"))
                        .on_let_go(cx.listener(|probe, (): &(), _, _| probe.short += 1))
                        .on_hold(
                            HOLD,
                            cx.listener(|probe, (): &(), _, cx| {
                                probe.stopped += 1;
                                cx.notify();
                            }),
                        ),
                )
                .child(
                    Button::icon_only("forget", IconName::Trash, "Forget")
                        .small()
                        .danger()
                        .outline()
                        .on_hold(
                            HOLD,
                            cx.listener(|probe, (): &(), _, cx| {
                                probe.forgotten += 1;
                                cx.notify();
                            }),
                        ),
                )
                .child(Button::new("other").label("Other").on_click(|_, _, _| {}))
        }
    }

    const IDS: [&str; 5] = ["stop", "stop-ring", "forget", "forget-ring", "other"];

    fn open(cx: &mut TestAppContext) -> (Entity<Probe>, VisualTestContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe::default());
        let window: VisualTestContext = window.clone();
        window.run_until_parked();
        (probe, window)
    }

    fn middle(window: &mut VisualTestContext, id: &'static str) -> Point<Pixels> {
        window
            .debug_bounds(id)
            .expect("each button is drawn")
            .center()
    }

    /// Moves the clock on by `ms` and draws the frame a hold under way asks for.
    fn wait(window: &mut VisualTestContext, ms: u64) {
        window.executor().advance_clock(Duration::from_millis(ms));
        window.update(TestWindowExt::render_frame);
        window.run_until_parked();
    }

    fn mouse(window: &mut VisualTestContext, at: Point<Pixels>, down: bool) {
        window.simulate_mouse_move(at, None, Modifiers::none());
        if down {
            window.simulate_event(MouseDownEvent {
                position: at,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            });
        } else {
            window.simulate_event(MouseUpEvent {
                position: at,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            });
        }
        window.run_until_parked();
    }

    fn key(window: &mut VisualTestContext, key: &'static str, down: bool, repeat: bool) {
        let keystroke = Keystroke::parse(key).expect("a key GPUI knows");
        window.update(|window, cx| {
            let event = if down {
                PlatformInput::KeyDown(KeyDownEvent {
                    keystroke,
                    is_held: repeat,
                    prefer_character_input: false,
                })
            } else {
                PlatformInput::KeyUp(KeyUpEvent { keystroke })
            };
            window.dispatch_event(event, cx);
        });
        window.run_until_parked();
    }

    fn long_press(window: &mut VisualTestContext, phase: TouchPhase, at: Point<Pixels>) {
        window.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::LongPress(LongPressEvent {
                    phase,
                    start_position: at,
                    position: at,
                }),
                cx,
            );
        });
        window.run_until_parked();
    }

    fn tree_and_boxes(window: &mut VisualTestContext) -> String {
        format!("{}\n{}", test::a11y_tree(window), test::boxes(window, &IDS))
    }

    fn stopped(probe: &Entity<Probe>, window: &VisualTestContext) -> usize {
        probe.read_with(window, |probe, _| probe.stopped)
    }

    /// At rest under the pointer, held halfway and done: what assistive technology is told and where the ring stands.
    #[gpui::test]
    fn a_hold_runs_only_once_its_time_is_up(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx);
        let at = middle(&mut window, "stop");
        window.simulate_mouse_move(at, None, Modifiers::none());
        window.run_until_parked();
        insta::assert_snapshot!("structure_hold_rest", tree_and_boxes(&mut window));
        mouse(&mut window, at, true);
        wait(&mut window, 400);
        insta::assert_snapshot!("structure_hold_halfway", tree_and_boxes(&mut window));
        assert_eq!(stopped(&probe, &window), 0, "halfway, nothing has run");
        wait(&mut window, 399);
        assert_eq!(stopped(&probe, &window), 0, "a moment before its time");
        wait(&mut window, 1);
        assert_eq!(stopped(&probe, &window), 1, "its time is up");
        insta::assert_snapshot!("structure_hold_done", tree_and_boxes(&mut window));
        mouse(&mut window, at, false);
        wait(&mut window, 2000);
        assert_eq!(
            stopped(&probe, &window),
            1,
            "letting go once done runs nothing more"
        );
        // The ring comes back with the pointer.
        window.simulate_mouse_move(at + point(px(1.), px(0.)), None, Modifiers::none());
        window.run_until_parked();
        assert!(window.debug_bounds("stop-ring").is_some());
    }

    #[gpui::test]
    fn letting_go_or_leaving_before_its_time_runs_nothing(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx);
        let at = middle(&mut window, "stop");
        // Let go at half its time: the ring empties and goes on standing under the pointer.
        mouse(&mut window, at, true);
        wait(&mut window, 400);
        mouse(&mut window, at, false);
        wait(&mut window, 2000);
        assert_eq!(stopped(&probe, &window), 0);
        assert!(window.debug_bounds("stop-ring").is_some());
        assert!(
            !test::a11y_tree(&mut window).contains("numeric_value"),
            "no hold, no value"
        );
        // Let go a moment before its time.
        mouse(&mut window, at, true);
        wait(&mut window, 799);
        mouse(&mut window, at, false);
        wait(&mut window, 2000);
        assert_eq!(stopped(&probe, &window), 0);
        // The pointer leaves while it holds: the hold ends and the ring goes.
        mouse(&mut window, at, true);
        wait(&mut window, 400);
        window.simulate_mouse_move(point(px(600.), px(400.)), None, Modifiers::none());
        wait(&mut window, 2000);
        assert_eq!(stopped(&probe, &window), 0);
        assert!(window.debug_bounds("stop-ring").is_none());
        mouse(&mut window, point(px(600.), px(400.)), false);
        // Holding again from the start runs it.
        mouse(&mut window, at, true);
        wait(&mut window, 800);
        assert_eq!(stopped(&probe, &window), 1);
    }

    #[gpui::test]
    fn a_hold_that_ends_early_is_told(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx);
        probe.update(&mut window, |probe, cx| {
            probe.hints = true;
            cx.notify();
        });
        window.run_until_parked();
        let short = |window: &VisualTestContext| probe.read_with(window, |probe, _| probe.short);
        let says = |window: &mut VisualTestContext| {
            let tree = test::a11y_tree(window);
            tree.contains("Status \"Keep holding\"")
        };
        let at = middle(&mut window, "stop");
        assert!(!says(&mut window));

        mouse(&mut window, at, true);
        wait(&mut window, 300);
        assert!(!says(&mut window), "it is still held");
        mouse(&mut window, at, false);
        assert_eq!(short(&window), 1);
        assert!(says(&mut window), "{}", test::a11y_tree(&mut window));
        insta::assert_snapshot!("structure_hold_short", tree_and_boxes(&mut window));
        wait(&mut window, 1600);
        assert!(!says(&mut window), "only for a while");

        // Held again, it stops saying so. The pointer that leaves ends a hold too.
        mouse(&mut window, at, true);
        mouse(&mut window, at, false);
        mouse(&mut window, at, true);
        assert!(!says(&mut window));
        window.simulate_mouse_move(point(px(600.), px(400.)), None, Modifiers::none());
        window.run_until_parked();
        assert_eq!(short(&window), 3);

        // So does the focus that leaves the keys, and one held for its time does not. The press gave it the focus.
        key(&mut window, "space", true, false);
        window.update(Window::focus_next);
        window.run_until_parked();
        assert_eq!(short(&window), 4);
        window.update(Window::focus_prev);
        window.run_until_parked();
        key(&mut window, "space", false, false);
        key(&mut window, "space", true, false);
        wait(&mut window, 800);
        key(&mut window, "space", false, false);
        assert_eq!((short(&window), stopped(&probe, &window)), (4, 1));
    }

    #[test]
    fn the_icon_swings_to_the_left_to_the_right_and_home_twice() {
        for (progress, offset) in [
            (0., 0.),
            (0.125, -3.),
            (0.25, 0.),
            (0.375, 3.),
            (0.5, 0.),
            (0.625, -3.),
            (1., 0.),
        ] {
            assert!((swing(progress) - offset).abs() < 0.01, "at {progress}");
        }
    }

    #[gpui::test]
    fn space_and_return_hold_it_as_the_pointer_does(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx);
        window.update(Window::focus_next);
        window.run_until_parked();
        // Space held: the ring stands in the middle of the button, and a key's repeats start nothing new.
        key(&mut window, "space", true, false);
        wait(&mut window, 400);
        insta::assert_snapshot!("structure_hold_keys_halfway", tree_and_boxes(&mut window));
        key(&mut window, "space", true, true);
        wait(&mut window, 400);
        assert_eq!(stopped(&probe, &window), 1, "Space held for its time");
        key(&mut window, "space", false, false);
        assert_eq!(stopped(&probe, &window), 1);
        // Return let go early runs nothing; held for its time, it runs.
        key(&mut window, "enter", true, false);
        wait(&mut window, 300);
        key(&mut window, "enter", false, false);
        wait(&mut window, 2000);
        assert_eq!(stopped(&probe, &window), 1, "Return let go early");
        key(&mut window, "enter", true, false);
        wait(&mut window, 800);
        key(&mut window, "enter", false, false);
        assert_eq!(stopped(&probe, &window), 2, "Return held for its time");
        // The focus leaving while the keys hold it ends the hold.
        key(&mut window, "space", true, false);
        wait(&mut window, 400);
        window.update(Window::focus_next);
        wait(&mut window, 2000);
        key(&mut window, "space", false, false);
        assert_eq!(stopped(&probe, &window), 2, "the focus left");
        // Space with a modifier is no press.
        window.update(Window::focus_prev);
        window.run_until_parked();
        key(&mut window, "shift-space", true, false);
        wait(&mut window, 2000);
        key(&mut window, "shift-space", false, false);
        assert_eq!(stopped(&probe, &window), 2, "Shift-Space");
    }

    /// A tap is no hold: the system gives it as a press and a release at once, which let go at once.
    #[gpui::test]
    fn a_finger_holds_it_from_its_long_press(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx);
        let at = middle(&mut window, "stop");
        long_press(&mut window, TouchPhase::Started, at);
        wait(&mut window, 400);
        assert!(
            window.debug_bounds("stop-ring").is_some(),
            "the ring stands under the finger"
        );
        wait(&mut window, 400);
        assert_eq!(stopped(&probe, &window), 1);
        long_press(&mut window, TouchPhase::Ended, at);
        assert!(
            window.debug_bounds("stop-ring").is_none(),
            "the ring goes with the finger"
        );
        // Lifted early, or moved off the button.
        long_press(&mut window, TouchPhase::Started, at);
        wait(&mut window, 300);
        long_press(&mut window, TouchPhase::Ended, at);
        wait(&mut window, 2000);
        assert_eq!(stopped(&probe, &window), 1, "lifted early");
        long_press(&mut window, TouchPhase::Started, at);
        wait(&mut window, 300);
        long_press(&mut window, TouchPhase::Moved, point(px(600.), px(400.)));
        wait(&mut window, 2000);
        long_press(&mut window, TouchPhase::Ended, point(px(600.), px(400.)));
        assert_eq!(stopped(&probe, &window), 1, "moved off");
        // A tap.
        window.simulate_click(at, Modifiers::none());
        wait(&mut window, 2000);
        assert_eq!(stopped(&probe, &window), 1, "a tap");
    }

    #[gpui::test]
    fn a_disabled_hold_button_cannot_be_held(cx: &mut TestAppContext) {
        let (probe, mut window) = open(cx);
        let at = middle(&mut window, "stop");
        mouse(&mut window, at, true);
        wait(&mut window, 400);
        probe.update(&mut window, |probe, cx| {
            probe.disabled = true;
            cx.notify();
        });
        wait(&mut window, 2000);
        mouse(&mut window, at, false);
        assert_eq!(stopped(&probe, &window), 0, "disabled while held");
        assert!(window.debug_bounds("stop-ring").is_none());
        mouse(&mut window, at, true);
        wait(&mut window, 2000);
        mouse(&mut window, at, false);
        assert_eq!(stopped(&probe, &window), 0, "held while disabled");
        let stop = window.update(|window, _| window.find("stop"));
        assert_eq!(stop.disabled(), Some(true));
    }

    /// Reduced motion leaves the hold as it is and draws the arc whole at once.
    #[gpui::test]
    fn under_reduced_motion_it_still_asks_for_the_hold(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_reduce_motion(true));
        let (probe, mut window) = open(cx);
        let at = middle(&mut window, "forget");
        mouse(&mut window, at, true);
        wait(&mut window, 100);
        assert_eq!(probe.read_with(&window, |probe, _| probe.forgotten), 0);
        assert!(
            test::a11y_tree(&mut window).contains("numeric_value=13"),
            "assistive technology still hears the time go: {}",
            test::a11y_tree(&mut window)
        );
        wait(&mut window, 700);
        assert_eq!(probe.read_with(&window, |probe, _| probe.forgotten), 1);
    }

    /// What a scene test does to the probe before it draws, and how long it waits after.
    #[derive(Clone, Copy)]
    enum Input {
        /// The pointer off every button.
        Away,
        /// The pointer resting on a button.
        Over(&'static str),
        /// A button held down by the pointer.
        Down(&'static str),
        /// The first button held by Space.
        Space,
        /// A button held down and let go after so many milliseconds.
        LetGo(&'static str, u64),
    }

    impl Input {
        fn apply(self, window: &mut Window, cx: &mut App) {
            let move_to = |window: &mut Window, cx: &mut App, at| {
                window.dispatch_event(
                    PlatformInput::MouseMove(MouseMoveEvent {
                        position: at,
                        ..Default::default()
                    }),
                    cx,
                );
            };
            let press = |window: &mut Window, cx: &mut App, at, down: bool| {
                let event = if down {
                    PlatformInput::MouseDown(MouseDownEvent {
                        position: at,
                        button: MouseButton::Left,
                        click_count: 1,
                        ..Default::default()
                    })
                } else {
                    PlatformInput::MouseUp(MouseUpEvent {
                        position: at,
                        button: MouseButton::Left,
                        click_count: 1,
                        ..Default::default()
                    })
                };
                window.dispatch_event(event, cx);
            };
            match self {
                Self::Away => move_to(window, cx, point(px(230.), px(190.))),
                Self::Over(id) => move_to(window, cx, scene_point(id)),
                Self::Down(id) => {
                    move_to(window, cx, scene_point(id));
                    press(window, cx, scene_point(id), true);
                }
                Self::Space => {
                    window.focus_next(cx);
                    let space = Keystroke::parse("space").expect("a key GPUI knows");
                    window.dispatch_event(
                        PlatformInput::KeyDown(KeyDownEvent {
                            keystroke: space,
                            is_held: false,
                            prefer_character_input: false,
                        }),
                        cx,
                    );
                }
                Self::LetGo(id, ms) => {
                    move_to(window, cx, scene_point(id));
                    press(window, cx, scene_point(id), true);
                    cx.background_executor()
                        .advance_clock(Duration::from_millis(ms));
                    press(window, cx, scene_point(id), false);
                }
            }
        }
    }

    /// A point on the button `id` in the scene, a little off its middle, as a pointer rests.
    fn scene_point(id: &str) -> Point<Pixels> {
        match id {
            "stop" => point(px(50.), px(40.)),
            _ => point(px(36.), px(96.)),
        }
    }

    /// Each state the probe is drawn in, and how long after its input.
    const STATES: [(&str, Input, u64); 8] = [
        ("rest", Input::Away, 0),
        ("the pointer on it", Input::Over("stop"), 0),
        ("held halfway", Input::Down("stop"), 400),
        ("held halfway by Space", Input::Space, 400),
        ("let go at half, emptying", Input::LetGo("stop", 400), 75),
        ("done", Input::Down("stop"), 800),
        ("small danger held a quarter", Input::Down("forget"), 200),
        ("small danger done", Input::Down("forget"), 800),
    ];

    fn frames(look: ThemeMode, reduced: bool) -> Vec<(&'static str, String)> {
        drawn(&STATES, look, reduced, Probe::default)
    }

    /// The view `make` gives in each of `states`.
    fn drawn<V: Render>(
        states: &[(&'static str, Input, u64)],
        look: ThemeMode,
        reduced: bool,
        make: fn() -> V,
    ) -> Vec<(&'static str, String)> {
        states
            .iter()
            .map(|&(state, input, ms)| {
                let mut scene = SceneTest::new(Assets);
                scene.app().update(|cx| {
                    cx.set_global(Theme::new(&Scheme::SASEON, look));
                    cx.set_reduce_motion(reduced);
                });
                let frame = scene.draw_after_waiting(
                    size(px(240.), px(200.)),
                    move |_, cx| cx.new(|_| make()),
                    move |window, cx| input.apply(window, cx),
                    Duration::from_millis(ms),
                );
                (state, frame)
            })
            .collect()
    }

    #[test]
    fn hold_buttons_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut all = String::new();
            for (state, frame) in frames(look, false) {
                all.push_str(state);
                all.push('\n');
                all.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_hold_{name}"), all);
        }
    }

    /// A round button held to switch off.
    struct Dial;

    impl Render for Dial {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(24.))
                .child(Button::dial("stop", IconName::Power, "Power").on_hold(HOLD, |(), _, _| {}))
        }
    }

    const DIAL: [(&str, Input, u64); 6] = [
        ("rest", Input::Away, 0),
        ("the pointer on it", Input::Over("stop"), 0),
        ("held halfway", Input::Down("stop"), 400),
        ("held halfway by Space", Input::Space, 400),
        ("let go at half, emptying", Input::LetGo("stop", 400), 75),
        ("done", Input::Down("stop"), 800),
    ];

    #[test]
    fn a_dial_fills_its_own_ring_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut all = String::new();
            for (state, frame) in drawn(&DIAL, look, false, || Dial) {
                all.push_str(state);
                all.push('\n');
                all.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_dial_{name}"), all);
        }
        let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        let frames: std::collections::BTreeMap<_, _> =
            drawn(&DIAL, ThemeMode::Light, false, || Dial)
                .into_iter()
                .collect();
        for state in ["rest", "the pointer on it", "done"] {
            assert_eq!(
                arcs(&frames[state], &theme),
                Vec::<String>::new(),
                "{state}"
            );
        }
        // Held by the pointer or by a key, it is the same arc on the same ring, and no other stands at the pointer.
        let half = arcs(&frames["held halfway"], &theme);
        assert_eq!(half.len(), 1);
        assert_eq!(half, arcs(&frames["held halfway by Space"], &theme));
        assert_eq!(
            paths(&frames["held halfway"], theme.panel()),
            Vec::<String>::new()
        );
        // Its face does not fill, so its icon keeps the ink.
        let icon = format!("icon  {}", test::hex(theme.ink()));
        for (state, frame) in &frames {
            assert!(frame.contains(&icon), "{state}:\n{frame}");
        }
    }

    /// The paths of `colour` in a frame, each as its colour and `wxh`, wherever it stands: how a path is cut into
    /// pieces changes with where it stands.
    fn paths(frame: &str, colour: gpui::Hsla) -> Vec<String> {
        let colour = test::hex(colour);
        frame
            .lines()
            .filter_map(|line| {
                let words: Vec<&str> = line.split_whitespace().collect();
                (words.len() >= 4 && words[0] == "path" && words[1].starts_with(&colour))
                    .then(|| format!("{} {}", words[1], words[3]))
            })
            .collect()
    }

    /// The accent's paths in a frame that are no plate: the arc.
    fn arcs(frame: &str, theme: &Theme) -> Vec<String> {
        let round: Vec<&str> = frame
            .lines()
            .filter(|line| !line.contains(" corners "))
            .collect();
        paths(&round.join("\n"), theme.accent())
    }

    #[test]
    fn the_arc_fills_with_the_time_or_whole_at_once_under_reduced_motion() {
        let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        let moving: std::collections::BTreeMap<_, _> =
            frames(ThemeMode::Light, false).into_iter().collect();
        let still: std::collections::BTreeMap<_, _> =
            frames(ThemeMode::Light, true).into_iter().collect();
        assert_eq!(arcs(&moving["rest"], &theme), Vec::<String>::new());
        assert_eq!(
            arcs(&moving["the pointer on it"], &theme),
            Vec::<String>::new(),
            "empty until held"
        );
        let half = arcs(&moving["held halfway"], &theme);
        assert_eq!(half.len(), 1, "{}", moving["held halfway"]);
        assert_eq!(half, arcs(&moving["held halfway by Space"], &theme));
        let quarter = arcs(&moving["small danger held a quarter"], &theme);
        assert_eq!(quarter.len(), 1);
        assert_ne!(quarter, half, "the arc grows with the time");
        assert_eq!(
            arcs(&moving["done"], &theme),
            Vec::<String>::new(),
            "done, the ring goes"
        );
        // Reduced, the arc is whole from the start of the hold, a quarter or a half in.
        let whole = arcs(&still["held halfway"], &theme);
        assert_eq!(whole.len(), 1);
        assert_ne!(whole, half);
        assert_eq!(whole, arcs(&still["small danger held a quarter"], &theme));
        assert_eq!(whole, arcs(&still["held halfway by Space"], &theme));
        // Let go, it is empty at once.
        assert_eq!(
            arcs(&still["let go at half, emptying"], &theme),
            Vec::<String>::new()
        );
        assert_eq!(
            arcs(&moving["let go at half, emptying"], &theme).len(),
            1,
            "emptying"
        );
    }

    /// A button has one action, the last it is given, as it has one variant.
    #[test]
    fn the_last_action_given_is_the_one_a_button_has() {
        let held = || {
            Button::new("stop")
                .label("Stop")
                .on_hold(HOLD, |(): &(), _, _| {})
        };
        assert!(matches!(
            held().on_click(|_, _, _| {}).action,
            Some(super::super::Action::Click(_))
        ));
        assert!(matches!(
            Button::new("stop")
                .label("Stop")
                .on_click(|_, _, _| {})
                .on_hold(HOLD, |(): &(), _, _| {})
                .action,
            Some(super::super::Action::Hold(time, _)) if time == HOLD
        ));
    }

    #[test]
    fn the_arc_runs_clockwise_from_the_top() {
        let middle = point(px(24.), px(24.));
        for (held, x, y) in [(0.25, 43., 24.), (0.5, 24., 43.), (0.75, 5., 24.)] {
            let end = arc_end(middle, RADIUS, held);
            assert!(
                (f32::from(end.x) - x).abs() < 0.01 && (f32::from(end.y) - y).abs() < 0.01,
                "at {held} the arc ends at {end:?}, not ({x}, {y})"
            );
        }
        assert!(arc(middle, RADIUS, 0.).is_none());
        assert!(arc(middle, RADIUS, 0.5).is_some());
        assert!(arc(middle, RADIUS, 1.).is_some());
    }

    /// The ring is filled with the panel whole, so its arc and its line stand on the panel, as the theme's pairs of the
    /// accent and the ink on the panel hold them, wherever the ring is: on a filled button too.
    #[test]
    fn the_ring_stands_on_the_panel_wherever_it_is() {
        let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        let frames: std::collections::BTreeMap<_, _> =
            frames(ThemeMode::Light, false).into_iter().collect();
        for state in [
            "held halfway",
            "held halfway by Space",
            "small danger held a quarter",
        ] {
            let frame = &frames[state];
            assert_eq!(
                paths(frame, theme.panel()),
                [format!("{} 38x38", test::hex(theme.panel()))],
                "{state}: the circle is the panel, whole\n{frame}"
            );
            assert_eq!(arcs(frame, &theme).len(), 1, "{state}");
        }
    }
}
