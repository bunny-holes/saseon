//! Living links share the board's lattice, so a moving contour never changes a hit target.

use std::f32::consts::TAU;

use gpui::{
    AnimationExt as _, Bounds, Hsla, IntoElement, ParentElement as _, PathBuilder, Pixels, Point,
    SpringAnimation, SpringConfig, Styled as _, Window, div, point, px,
};

use super::PieceVariant;
use crate::draw::{circle, polygon};
use crate::theme::Theme;

type Spot = Point<Pixels>;

fn shift(p: Spot, x: f32, y: f32) -> Spot {
    point(p.x + px(x), p.y + px(y))
}

fn dot(window: &mut Window, p: Spot, r: f32, paint: Hsla) {
    if let Some(path) = circle(p, r, PathBuilder::fill()) {
        window.paint_path(path, paint);
    }
}

/// Widely spaced currents change curvature, without changing brightness.
pub(super) fn field(bounds: Bounds<Pixels>, theme: &Theme, phase: f32, window: &mut Window) {
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let color = theme.signal();
    for strand in 0..9 {
        let depth = strand as f32 / 8.;
        let at = |t: f32| {
            let wave = (TAU * (t * 0.87 + depth * 0.32) + 0.29 * (phase * TAU + depth).sin()).sin();
            let y =
                0.24 + depth * 0.5 + wave * 0.19 + 0.09 * (TAU * (t * 1.7 - depth * 0.27)).sin();
            shift(bounds.origin, w * t, h * y)
        };
        let mut path = PathBuilder::stroke(px(0.8));
        path.move_to(at(0.));
        for i in 1..=72 {
            path.line_to(at(i as f32 / 72.));
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, color.opacity(0.055 + 0.018 * depth));
        }
    }
}

fn along([start, end]: [Spot; 2], t: f32, bend: f32) -> Spot {
    let (x, y) = (f32::from(end.x - start.x), f32::from(end.y - start.y));
    let offset = bend * (std::f32::consts::PI * t).sin();
    shift(start, x * t - y * offset, y * t + x * offset)
}

/// A strand meets the interior of each membrane. The ends are covered by
/// the nodes, including when their contours contract.
pub(super) fn link(ends: [Spot; 2], live: bool, phase: f32, theme: &Theme, window: &mut Window) {
    if !live {
        for i in 1..16 {
            dot(
                window,
                along(ends, i as f32 / 16., 0.),
                1.,
                theme.muted().opacity(0.65),
            );
        }
        return;
    }
    let color = theme.signal();
    let bend = 0.095 * (phase * TAU * 2.).sin();
    for (spread, width, alpha) in [(-0.055, 1., 0.32), (0.055, 1., 0.32), (0., 1.75, 0.72)] {
        let mut path = PathBuilder::stroke(px(width));
        path.move_to(ends[0]);
        for i in 1..=32 {
            path.line_to(along(ends, i as f32 / 32., bend + spread));
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, color.opacity(alpha));
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Node {
    pub(super) variant: PieceVariant,
    pub(super) selected: bool,
    pub(super) focused: bool,
}

impl Node {
    /// The spring belongs to the piece's stable id. It can reverse while
    /// settling, without changing the text position or restarting the board.
    pub(super) fn layer(
        self,
        phase: super::dots::Phase,
        theme: &Theme,
        still: bool,
    ) -> impl IntoElement + use<> {
        let theme = *theme;
        let target = if self.selected { 1_f32 } else { 0. };
        div().absolute().inset_0().with_spring(
            "membrane",
            SpringAnimation::new(SpringConfig::new(145., 16., 1.))
                .to(target)
                .with_epsilon(0.001),
            move |layer, expansion| {
                layer.child(super::piece::over(move |bounds, window| {
                    let pointer = (!still).then(|| window.mouse_position());
                    self.paint(bounds, phase.get(), expansion, pointer, &theme, window);
                }))
            },
        )
    }

    fn paint(
        self,
        bounds: Bounds<Pixels>,
        phase: f32,
        expansion: f32,
        pointer: Option<Spot>,
        theme: &Theme,
        window: &mut Window,
    ) {
        let center = bounds.center();
        let unit = f32::from(bounds.size.height) / 2.;
        if unit < 1. {
            return;
        }
        let local = self.variant == PieceVariant::Accent;
        let quiet = matches!(
            self.variant,
            PieceVariant::Offline | PieceVariant::Aside | PieceVariant::Pending
        );
        let color = if quiet { theme.muted() } else { theme.signal() };
        let angle = if quiet { 0. } else { TAU * phase };
        let (pull_x, pull_y) = pointer.filter(|_| !quiet).map_or((0., 0.), |p| {
            let x = f32::from(p.x - center.x) / unit;
            let y = f32::from(p.y - center.y) / unit;
            let strength = (1. - x.hypot(y) / 2.4).clamp(0., 1.) * 0.09;
            (x * strength, y * strength)
        });
        let seed = f32::from(center.x) * 0.023 + f32::from(center.y) * 0.017;
        let pulse = (angle * 2. + seed).sin();
        let shape = |t: f32, scale: f32, layer: f32| {
            let (s, c) = t.sin_cos();
            let r = unit
                * scale
                * (1.
                    + 0.061 * (3. * t + angle + seed + layer).sin()
                    + 0.026 * (5. * t - angle + layer).cos()
                    + 0.052 * pulse
                    + 0.065 * expansion
                    + pull_x * c
                    + pull_y * s);
            shift(center, c * r * 1.33, s * r)
        };
        let contour = |scale: f32, layer: f32, pen: PathBuilder| {
            let points: [_; 80] =
                std::array::from_fn(|i| shape(i as f32 * TAU / 80., scale, layer));
            polygon(&points, pen)
        };
        let mut fill = |scale, paint: Hsla| {
            if let Some(path) = contour(scale, 0., PathBuilder::fill()) {
                window.paint_path(path, paint);
            }
        };
        fill(1., theme.panel());
        if !quiet {
            fill(1., color.opacity(if local { 0.21 } else { 0.055 }));
            // A pair of translucent crescents follows the changing membrane.
            for depth in [0.93, 0.86] {
                fill(depth, theme.panel().opacity(0.22));
            }
        }
        let mut line = |scale, layer, width, paint: Hsla| {
            if let Some(path) = contour(scale, layer, PathBuilder::stroke(px(width))) {
                window.paint_path(path, paint);
            }
        };
        if !quiet {
            line(0.91, 1.5, 1.1, color.opacity(0.34));
        }
        line(
            1.,
            0.,
            if local { 2. } else { 1. },
            color.opacity(if local { 1. } else { 0.72 }),
        );
        if expansion > 0.01 {
            line(1. + 0.105 * expansion, 0., 2. * expansion, theme.ink());
        }
        if self.focused {
            line(1.19, 0., 2., theme.ring());
        }
        if quiet {
            for i in 0..24 {
                dot(window, shape(TAU * i as f32 / 24., 0.86, 0.), 0.9, color);
            }
        } else if local {
            // A steady, short stroke distinguishes this device even in monochrome.
            let mut bar = PathBuilder::stroke(px(2.5));
            bar.move_to(shift(center, -unit * 0.18, -unit * 0.48));
            bar.line_to(shift(center, unit * 0.18, -unit * 0.48));
            if let Ok(path) = bar.build() {
                window.paint_path(path, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fibre_is_anchored_even_at_full_bend() {
        let ends = [point(px(20.), px(10.)), point(px(120.), px(60.))];
        for bend in [-0.12, 0., 0.12] {
            assert_eq!(along(ends, 0., bend), ends[0]);
            assert_eq!(along(ends, 1., bend), ends[1]);
        }
    }
}
