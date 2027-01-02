//! The switch, the checkbox and the radio. What changes between off and on is one number that a spring moves.

use gpui::{
    App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    PathBuilder, Pixels, Point, RenderOnce, Rgba, SharedString, Styled as _, Window, canvas, div,
    point, prelude::FluentBuilder as _, px,
};
use gpui_base::motion::{Spring, spring};

use super::{Fade, Outline, Pace, polygon};
use crate::theme::Theme;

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

/// Between the edge of a switch and its knob.
const CLEAR: f32 = 3.;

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
    /// Whether a press does something, so that it shows the pointer.
    pub(crate) live: bool,
    /// Whether it is drawn as one that does nothing now.
    pub(crate) dim: bool,
    pub(crate) keyboard: bool,
    pub(crate) group: SharedString,
    pub(crate) theme: Theme,
}

impl RenderOnce for ControlFace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let target = if self.on { 1. } else { 0. };
        let policy = Spring::new(Pace::Settle.duration());
        let on = f32::clamp(spring((self.id, "on"), target, policy, window, cx), 0., 1.);
        let (theme, (width, height)) = (self.theme, self.size);
        let shape = Outline(match self.made {
            Made::Switch | Made::Radio => height / 2.,
            Made::Check | Made::Dash => height * 0.25,
        });
        let off = match self.made {
            Made::Switch => theme.hair().blend(theme.ink().opacity(0.12)),
            _ => theme.panel(),
        };
        let fill = between(off, theme.accent(), on);
        // A box that is off is only its line, so the line is clearer than a hairline.
        let line = between(
            theme.hair().blend(theme.ink().opacity(0.3)),
            theme.accent(),
            on,
        );
        let lit = theme.hover(fill);
        let face = div()
            .absolute()
            .inset_0()
            .rounded(shape.radius())
            .bg(fill)
            .when(self.made != Made::Switch, |face| {
                face.border_1().border_color(line)
            })
            .when(self.live, |face| {
                face.group_hover(self.group, move |style| style.bg(lit))
            })
            .when(self.dim, |face| face.opacity(Fade::Disabled.share()));
        let face = match self.made {
            Made::Switch => {
                let knob = height - 2. * CLEAR;
                face.child(
                    div()
                        .absolute()
                        .top(px(CLEAR))
                        .left(px(CLEAR + on * (width - height)))
                        .size(px(knob))
                        .rounded_full()
                        .bg(gpui::white()),
                )
            }
            Made::Radio => {
                let dot = height * 0.4 * on;
                face.flex()
                    .items_center()
                    .justify_center()
                    .child(div().size(px(dot)).rounded_full().bg(theme.onaccent()))
            }
            made => face.when(on > 0., |face| {
                let ink = theme.onaccent();
                face.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window: &mut Window, _: &mut App| {
                            let tick = tick(bounds, made == Made::Dash, on);
                            if let Some(path) = polygon(&tick, PathBuilder::fill()) {
                                window.paint_path(path, ink);
                            }
                        },
                    )
                    .absolute()
                    .size_full(),
                )
            }),
        };
        div()
            .absolute()
            .inset_0()
            .child(face)
            .when(self.keyboard, |whole| {
                whole.child(shape.focus(theme.ring()))
            })
    }
}

/// `off` at 0, `on` at 1, and between them on the way.
fn between(off: Hsla, on: Hsla, share: f32) -> Hsla {
    let (from, to) = (Rgba::from(off), Rgba::from(on));
    let way = |from: f32, to: f32| from + (to - from) * share;
    Rgba {
        r: way(from.r, to.r),
        g: way(from.g, to.g),
        b: way(from.b, to.b),
        a: way(from.a, to.a),
    }
    .into()
}

/// The check or the dash, on a grid of 22 over `bounds`, grown to `share` of itself.
fn tick(bounds: Bounds<Pixels>, dash: bool, share: f32) -> Vec<Point<Pixels>> {
    let grid: &[(f32, f32)] = if dash {
        &[(5.5, 9.8), (16.5, 9.8), (16.5, 12.2), (5.5, 12.2)]
    } else {
        &[
            (5., 11.2),
            (6.8, 9.4),
            (9.6, 12.2),
            (15.4, 6.4),
            (17.2, 8.2),
            (9.6, 15.8),
        ]
    };
    let unit = f32::from(bounds.size.width) / 22. * share;
    grid.iter()
        .map(|(x, y)| bounds.center() + point(px((x - 11.) * unit), px((y - 11.) * unit)))
        .collect()
}
