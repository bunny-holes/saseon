//! The switch, the checkbox and the radio, in each of the ways an app can have them made
//! ([`Controls`](crate::styles::Controls)). One painter holds them all, so the three of a way are one family, and what
//! changes between off and on is one number that a spring moves.

use gpui::{
    App, Bounds, ElementId, Entity, Hsla, InteractiveElement as _, IntoElement, MouseDownEvent,
    MouseUpEvent, ParentElement as _, PathBuilder, Pixels, Point, RenderOnce, Rgba, SharedString,
    Styled as _, Window, canvas, div, point, prelude::FluentBuilder as _, px, size,
};
use gpui_base::motion::{Spring, spring};

use super::{Cut, Fade, Outline, Pace, Xy, circle, clip_to_band, polygon};
use crate::styles::{Controls, StyleSheet};
use crate::theme::{Role, Shade, Theme, ThemeMode};

/// What is made.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Made {
    Switch,
    /// A checkbox with its check.
    Check,
    /// A checkbox some of whose things are checked.
    Dash,
    Radio,
}

/// The outline of what is `made`, `width` by `height`, by which its focus ring goes too. Round a radio of the cut family,
/// a diamond, the ring is a square cut half way in at every corner.
fn outline_of(made: Made, controls: Controls, width: f32, height: f32) -> Outline {
    let square = Outline::Cut(Cut::default());
    match (made, controls) {
        (Made::Radio, Controls::Cut) => {
            let half = width / 2.;
            Outline::Cut(Cut::new(half, half, half, half))
        }
        (Made::Radio, _) => Outline::Rounded(width / 2.),
        (_, Controls::Instrument | Controls::Block) => square,
        (_, Controls::Cut) => Outline::Cut(Cut::top_right((height * 0.3).round())),
        (Made::Switch, Controls::Round) => Outline::Rounded(height / 2.),
        (_, Controls::Round) => Outline::Rounded(height * 0.34),
    }
}

/// The picture of a control, over the whole of its parent, which is `relative` and the hover group `group`, with the
/// ring round it while the keyboard has it.
#[derive(IntoElement)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "what a control says of itself, each apart from the others"
)]
pub(crate) struct ControlFace {
    pub(crate) id: ElementId,
    pub(crate) made: Made,
    /// Its width and its height.
    pub(crate) size: (f32, f32),
    pub(crate) on: bool,
    /// Whether a press does something, so that it shows the pointer and the press.
    pub(crate) live: bool,
    /// Whether it is drawn as one that does nothing now.
    pub(crate) dim: bool,
    pub(crate) keyboard: bool,
    pub(crate) group: SharedString,
    pub(crate) theme: Theme,
}

impl RenderOnce for ControlFace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let controls = StyleSheet::current(cx).made();
        let held = window.use_keyed_state((self.id.clone(), "held"), cx, |_, _| false);
        let target = if self.on { 1. } else { 0. };
        let policy = Spring::new(Pace::Settle.duration());
        let on = spring((self.id, "on"), target, policy, window, cx);
        let made = self.made;
        let (width, height) = self.size;
        let hand = Hand {
            theme: self.theme,
            night: Theme::new(self.theme.scheme(), ThemeMode::Dark),
            shape: outline_of(made, controls, width, height),
            on: f32::clamp(on, 0., 1.),
            held: self.live && *held.read(cx),
            over: false,
            dim: self.dim,
        };
        let painted = move |hand: Hand| {
            canvas(
                |_, _, _| (),
                move |bounds, (), window: &mut Window, _: &mut App| match made {
                    Made::Switch => hand.switch(controls, bounds, window),
                    _ => hand.mark(made, controls, bounds, window),
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        };
        let whole = || div().absolute().top_0().left_0().size_full();
        whole()
            .child(painted(hand))
            .when(self.live, |face| {
                face.child(
                    whole()
                        .invisible()
                        .group_hover(self.group, gpui::StyleRefinement::visible)
                        .child(painted(Hand { over: true, ..hand })),
                )
            })
            // Only a block goes in under a press.
            .when(self.live && controls == Controls::Block, |face| {
                face.child(presses(held))
            })
            .when(self.keyboard, |face| {
                face.child(hand.shape.focus(self.theme.ring()))
            })
    }
}

/// Notes in `held` whether the pointer holds the box down that this fills.
fn presses(held: Entity<bool>) -> impl IntoElement {
    let set = |held: &Entity<bool>, now: bool, cx: &mut App| {
        if *held.read(cx) != now {
            held.update(cx, |held, cx| {
                *held = now;
                cx.notify();
            });
        }
    };
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, _: &mut App| {
            let down = held.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if phase.bubble() && bounds.contains(&event.position) {
                    set(&down, true, cx);
                }
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase.capture() {
                    set(&held, false, cx);
                }
            });
        },
    )
    .absolute()
    .size_full()
}

/// How thick the ink line of a block is.
const LINE: f32 = 2.;
/// How far a block that is on stands out, and its shadow falls.
const DROP: f32 = 3.;
/// The room between a case and the cell lit in it.
const CASE: f32 = 3.;

/// What a control is painted from.
#[derive(Clone, Copy)]
struct Hand {
    theme: Theme,
    /// The dark look, which an instrument's case is a piece of in both looks.
    night: Theme,
    shape: Outline,
    /// From 0, off, to 1, on.
    on: f32,
    held: bool,
    /// Whether the pointer is on it.
    over: bool,
    dim: bool,
}

impl Hand {
    /// The light of an instrument, a step brighter under the pointer.
    fn light(&self) -> Hsla {
        if self.over {
            self.night.hover(self.night.accent())
        } else {
            self.night.accent()
        }
    }

    /// The fill of what is on, a step toward the ink under the pointer.
    fn accent(&self) -> Hsla {
        if self.over {
            self.theme.hover(self.theme.accent())
        } else {
            self.theme.accent()
        }
    }

    /// The line of what is off, ink under the pointer.
    fn hair(&self) -> Hsla {
        if self.over {
            self.theme.ink()
        } else {
            self.theme.hair()
        }
    }

    /// The line of what is on, which sets a light accent off the panel.
    fn edge(&self) -> Hsla {
        if self.over {
            self.theme.ink()
        } else {
            self.theme.ring()
        }
    }

    /// The fill of what is off.
    fn panel(&self) -> Hsla {
        if self.over {
            self.theme.panel2()
        } else {
            self.theme.panel()
        }
    }

    /// A cell of an instrument with no light in it, a shade lighter under the pointer.
    fn unlit(&self, shade: Shade, over: Shade) -> Hsla {
        let shade = if self.over { over } else { shade };
        self.theme.pair(Role::Surface, shade, shade)
    }

    /// Fades what is painted in `shape` toward the panel. The pieces lie on each other, so fading each would show the
    /// one under it.
    fn fade(&self, shape: &[Point<Pixels>], window: &mut Window) {
        if self.dim {
            let veil = self.theme.panel().opacity(1. - Fade::Disabled.share());
            fill(shape, veil, window);
        }
    }

    fn grey(&self, light: Shade, dark: Shade) -> Hsla {
        self.theme.pair(Role::Surface, light, dark)
    }

    /// `off` while it is off, `on` while it is on, and between them on the way.
    fn turn(&self, off: Hsla, on: Hsla) -> Hsla {
        let (from, to) = (Rgba::from(off), Rgba::from(on));
        let way = |from: f32, to: f32| from + (to - from) * self.on;
        Rgba {
            r: way(from.r, to.r),
            g: way(from.g, to.g),
            b: way(from.b, to.b),
            a: way(from.a, to.a),
        }
        .into()
    }

    /// Where a block is: out while it is on, in while it is held. With how far its shadow falls.
    fn stance(&self, bounds: Bounds<Pixels>) -> (Bounds<Pixels>, f32) {
        let (by, drop) = if self.dim {
            (0., 0.)
        } else if self.held {
            (LINE, 0.)
        } else {
            (-self.on, DROP * self.on)
        };
        (bounds + point(px(by), px(by)), drop)
    }

    /// The case of an instrument, black in both looks; in dark a line sets it off.
    fn case(&self, shape: impl Fn(f32) -> Vec<Point<Pixels>>, window: &mut Window) {
        fill(
            &shape(0.),
            self.theme.pair(Role::Surface, Shade::S950, Shade::S950),
            window,
        );
        if self.theme.mode() == ThemeMode::Dark {
            line(&shape(0.5), 1., self.theme.hair(), window);
        }
    }

    fn switch(self, controls: Controls, bounds: Bounds<Pixels>, window: &mut Window) {
        let theme = self.theme;
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let within = |x: f32, y: f32, width: f32, height: f32| {
            Bounds::new(
                bounds.origin + point(px(x), px(y)),
                size(px(width), px(height)),
            )
        };
        let silhouette = match controls {
            Controls::Instrument => {
                self.case(|inset| square(bounds, inset), window);
                let cell = (width - 2. * CASE) / 2.;
                let lit = within(CASE + self.on * cell, CASE, cell, height - 2. * CASE);
                let shape = Outline::Cut(Cut::top_right((height * 0.22).round()));
                let unlit = self.unlit(Shade::S500, Shade::S400);
                fill(
                    &shape.points(lit, 0.),
                    self.turn(unlit, self.light()),
                    window,
                );
                // The marks of a switch on an instrument, a ring for off and a bar for on, which read in any language.
                let (quiet, white) = (
                    theme.pair(Role::Surface, Shade::S400, Shade::S400),
                    theme.pair(Role::Surface, Shade::S50, Shade::S50),
                );
                let reach = height * 0.17;
                let middle =
                    |cell_of: f32| within(CASE + cell_of * cell, 0., cell, height).center();
                if let Some(ring) = circle(middle(0.), reach, PathBuilder::stroke(px(1.7))) {
                    window.paint_path(ring, self.turn(white, quiet));
                }
                let bar = middle(1.);
                let bar = Bounds::new(
                    bar - point(px(1.1), px(reach + 0.8)),
                    size(px(2.2), px(2. * reach + 1.6)),
                );
                fill(
                    &square(bar, 0.),
                    self.turn(quiet, self.night.onaccent()),
                    window,
                );
                square(bounds, 0.)
            }
            Controls::Cut => {
                let track = self.shape;
                let points = track.points(bounds, 0.);
                fill(&points, self.grey(Shade::S300, Shade::S700), window);
                // The colour comes in along a diagonal.
                let local: Vec<Xy> = points
                    .iter()
                    .map(|at| {
                        let at = *at - bounds.origin;
                        (f32::from(at.x), f32::from(at.y))
                    })
                    .collect();
                let come: Vec<Point<Pixels>> = clip_to_band(&local, 0., self.on * (width + height))
                    .into_iter()
                    .map(|(x, y)| bounds.origin + point(px(x), px(y)))
                    .collect();
                if self.on > 0. {
                    fill(&come, self.accent(), window);
                }
                line(
                    &track.points(bounds, 0.5),
                    1.,
                    self.edge().opacity(self.on),
                    window,
                );
                let knob = (width - 8.) * 0.54;
                let knob = within(4. + self.on * (width - 8. - knob), 4., knob, height - 8.);
                let shape = Outline::Cut(Cut::top_right((height * 0.22).round()));
                let quiet = self.grey(Shade::S600, Shade::S400);
                fill(
                    &shape.points(knob, 0.),
                    self.turn(quiet, theme.onaccent()),
                    window,
                );
                let (middle, reach) = (knob.center(), px(height * 0.15));
                let mut slash = PathBuilder::stroke(px(1.8));
                slash.move_to(middle + point(-reach, reach));
                slash.line_to(middle + point(reach, -reach));
                if let Ok(slash) = slash.build() {
                    let quiet = self.grey(Shade::S50, Shade::S900);
                    window.paint_path(slash, self.turn(quiet, self.accent()));
                }
                points
            }
            Controls::Block => {
                let (body, drop) = self.stance(bounds);
                if drop > 0. {
                    fill(
                        &square(body + point(px(drop), px(drop)), 0.),
                        theme.ink(),
                        window,
                    );
                }
                fill(&square(body, 0.), theme.ink(), window);
                fill(
                    &square(body, LINE),
                    self.turn(self.panel(), self.accent()),
                    window,
                );
                let knob = Bounds::new(
                    body.origin + point(px(self.on * (width - height)), px(0.)),
                    size(px(height), px(height)),
                );
                fill(&square(knob, 0.), theme.ink(), window);
                fill(&square(knob, LINE), self.panel(), window);
                let grip = height * 0.36;
                for at in [-5., 0., 5.] {
                    let bar = Bounds::new(
                        knob.center() + point(px(at - 1.), px(-grip / 2.)),
                        size(px(2.), px(grip)),
                    );
                    fill(&square(bar, 0.), theme.ink(), window);
                }
                square(body, 0.)
            }
            Controls::Round => {
                let pill = self.shape;
                fill(
                    &pill.points(bounds, 0.),
                    self.turn(self.hair(), self.edge()),
                    window,
                );
                let well = self.grey(Shade::S100, Shade::S800);
                fill(
                    &pill.points(bounds, 1.5),
                    self.turn(well, self.accent()),
                    window,
                );
                let from = height / 2.;
                let middle = bounds.origin + point(px(from + self.on * (width - height)), px(from));
                let radius = height * (0.25 + 0.11 * self.on);
                if let Some(knob) = circle(middle, radius, PathBuilder::fill()) {
                    window.paint_path(knob, self.turn(self.hair(), theme.onaccent()));
                }
                pill.points(bounds, 0.)
            }
        };
        self.fade(&silhouette, window);
    }

    fn mark(self, made: Made, controls: Controls, bounds: Bounds<Pixels>, window: &mut Window) {
        let theme = self.theme;
        let side = f32::from(bounds.size.width);
        let points = |bounds: Bounds<Pixels>, inset: f32| {
            if made == Made::Radio && controls == Controls::Cut {
                diamond(bounds, inset * std::f32::consts::SQRT_2)
            } else {
                self.shape.points(bounds, inset)
            }
        };
        let place = match controls {
            Controls::Instrument => {
                self.case(|inset| points(bounds, inset), window);
                let unlit = self.unlit(Shade::S700, Shade::S600);
                let lit = self.turn(unlit, self.light());
                // Light from above on the lit cell.
                let shine = theme.pair(Role::Primary, Shade::S200, Shade::S200);
                fill(&points(bounds, CASE), self.turn(unlit, shine), window);
                let under = Bounds::new(
                    bounds.origin + point(px(0.), px(0.75 * self.on)),
                    bounds.size - size(px(0.), px(0.75 * self.on)),
                );
                fill(&points(under, CASE + 0.01), lit, window);
                bounds.dilate(px(-1.5))
            }
            Controls::Block => {
                let (body, drop) = self.stance(bounds);
                if drop > 0. {
                    fill(
                        &points(body + point(px(drop), px(drop)), 0.),
                        theme.ink(),
                        window,
                    );
                }
                fill(&points(body, 0.), theme.ink(), window);
                fill(
                    &points(body, LINE),
                    self.turn(self.panel(), self.accent()),
                    window,
                );
                body
            }
            Controls::Cut | Controls::Round => {
                fill(
                    &points(bounds, 0.),
                    self.turn(self.hair(), self.edge()),
                    window,
                );
                fill(
                    &points(bounds, 1.5),
                    self.turn(self.panel(), self.accent()),
                    window,
                );
                bounds
            }
        };
        let ink = if controls == Controls::Instrument {
            self.night.onaccent()
        } else {
            theme.onaccent()
        };
        match (made, controls) {
            _ if self.on <= 0. => {}
            // The lamp itself says it.
            (Made::Radio, Controls::Instrument) => {}
            (Made::Radio, Controls::Cut) => {
                let reach = side * 0.21 * self.on;
                let dot = Bounds::new(
                    place.center() - point(px(reach), px(reach)),
                    size(px(2. * reach), px(2. * reach)),
                );
                fill(&diamond(dot, 0.), ink, window);
            }
            (Made::Radio, _) => {
                if let Some(dot) =
                    circle(place.center(), side * 0.19 * self.on, PathBuilder::fill())
                {
                    window.paint_path(dot, ink);
                }
            }
            _ => fill(&tick(place, made == Made::Dash, self.on), ink, window),
        }
        self.fade(&points(bounds, 0.), window);
    }
}

fn square(bounds: Bounds<Pixels>, inset: f32) -> Vec<Point<Pixels>> {
    Outline::Cut(Cut::default()).points(bounds, inset)
}

/// The square of a box stood on its corner, its corners `inset` in along the axes.
fn diamond(bounds: Bounds<Pixels>, inset: f32) -> Vec<Point<Pixels>> {
    let (middle, reach) = (bounds.center(), bounds.size.width / 2. - px(inset));
    [(0., -1.), (1., 0.), (0., 1.), (-1., 0.)]
        .map(|(x, y)| middle + point(reach * x, reach * y))
        .to_vec()
}

/// The check, all of it at 45 degrees, or the dash, on a grid of 22 over `bounds`, grown to `share` of itself.
fn tick(bounds: Bounds<Pixels>, dash: bool, share: f32) -> Vec<Point<Pixels>> {
    let grid: &[Xy] = if dash {
        &[(5., 9.4), (17., 9.4), (17., 12.6), (5., 12.6)]
    } else {
        &[
            (4., 11.),
            (6.5, 8.5),
            (9.5, 11.5),
            (15.5, 5.5),
            (18., 8.),
            (9.5, 16.5),
        ]
    };
    let unit = f32::from(bounds.size.width) / 22. * share;
    grid.iter()
        .map(|(x, y)| bounds.center() + point(px((x - 11.) * unit), px((y - 11.) * unit)))
        .collect()
}

fn fill(points: &[Point<Pixels>], color: Hsla, window: &mut Window) {
    if let Some(path) = polygon(points, PathBuilder::fill()) {
        window.paint_path(path, color);
    }
}

fn line(points: &[Point<Pixels>], width: f32, color: Hsla, window: &mut Window) {
    if let Some(path) = polygon(points, PathBuilder::stroke(px(width))) {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;
    use crate::assets::Assets;
    use crate::checkbox::Checkbox;
    use crate::component::Size;
    use crate::radio::Radio;
    use crate::switch::Switch;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{ActiveTheme as _, Scheme};
    use crate::{Disableable as _, Sizable as _};
    use gpui::AppContext as _;

    const WAYS: [(Controls, &str); 4] = [
        (Controls::Instrument, "instrument"),
        (Controls::Cut, "cut"),
        (Controls::Block, "block"),
        (Controls::Round, "round"),
    ];

    /// A switch, a checkbox and a radio of one way, off, on and disabled while on, and a checkbox some of whose things
    /// are checked.
    struct Family {
        way: Controls,
        on: bool,
    }

    impl Render for Family {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            let row = || div().flex().gap(px(8.));
            let states = [
                ("off", false, false),
                ("on", true, false),
                ("locked", true, true),
            ];
            let id = |part: &str, state: &str| ElementId::Name(format!("{part}-{state}").into());
            let turn = cx.listener(|family, on: &bool, _, cx| {
                family.on = *on;
                cx.notify();
            });
            StyleSheet::default().controls(self.way).scope(
                div()
                    .size_full()
                    .p(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .bg(theme.panel())
                    .child(row().children(states.map(|(state, on, locked)| {
                        Switch::new(id("switch", state))
                            .checked(on)
                            .disabled(locked)
                    })))
                    .child(
                        row()
                            .children(states.map(|(state, on, locked)| {
                                Checkbox::new(id("check", state))
                                    .checked(on)
                                    .disabled(locked)
                            }))
                            .child(Checkbox::new("check-some").indeterminate(true)),
                    )
                    .child(row().children(states.map(|(state, on, locked)| {
                        Radio::new(id("radio", state)).checked(on).disabled(locked)
                    })))
                    .child(
                        Switch::new("live")
                            .with_size(Size::Large)
                            .checked(self.on)
                            .on_change(turn),
                    ),
            )
        }
    }

    #[test]
    fn each_way_keeps_its_scene_in_both_looks() {
        for (way, name) in WAYS {
            for look in ThemeMode::ALL {
                let mut scene = SceneTest::new(Assets);
                scene
                    .app()
                    .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
                insta::assert_snapshot!(
                    format!("{name}_{}", look.name()),
                    scene.draw(size(px(220.), px(170.)), move |_, cx| {
                        cx.new(|_| Family { way, on: false })
                    })
                );
            }
        }
    }

    /// Which way a control is made changes its picture alone: what is read, how much room it takes and what the pointer
    /// and the keys do stay.
    #[gpui::test]
    fn every_way_is_read_measured_and_worked_alike(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let mut said = Vec::new();
        for (way, name) in WAYS {
            let (family, mut window) = test::open(cx, move |_, _| Family { way, on: false });
            let on = |window: &mut gpui::VisualTestContext| {
                family.read_with(window, |family, _| family.on)
            };
            said.push(format!(
                "{}{:?}",
                test::a11y_tree(&mut window),
                ["toggle", "check-off-box", "radio-off-box"].map(|id| window.debug_bounds(id))
            ));
            window.update(|window, cx| window.click("live", cx));
            window.run_until_parked();
            assert!(on(&mut window), "{name}: a press turns it on");
            window.simulate_keystrokes("tab");
            assert!(window.debug_bounds("focus-ring").is_some(), "{name}");
            window.update(|window, cx| window.press("space", cx));
            window.run_until_parked();
            assert!(!on(&mut window), "{name}: Space turns it off");
        }
        assert!(said.windows(2).all(|two| two[0] == two[1]), "{said:#?}");
    }
}
