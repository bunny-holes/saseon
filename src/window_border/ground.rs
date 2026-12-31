//! A window draws its edge before its rows. A row which supplies a different
//! background must leave the inside of that line and the glass beyond it alone.

use gpui::{
    App, Bounds, Hsla, IntoElement, PathBuilder, Pixels, Styled as _, Window, canvas, point, px,
};

use super::{Frames, LINE, WindowBorder, content_size};
use crate::draw::{self, Cut};

#[derive(Clone, Copy)]
struct Interior {
    bounds: Bounds<Pixels>,
    cut: Cut,
}

impl Interior {
    fn of(window: &Window, cx: &App) -> Option<Self> {
        let style = cx
            .try_global::<Frames>()?
            .0
            .get(&window.window_handle().window_id())?;
        let cut = style(WindowBorder::new()).drawn_cut(window);
        Some(Self {
            bounds: Bounds::new(point(LINE, LINE), content_size(window)),
            cut: cut.grown(-f32::from(LINE)),
        })
    }

    /// The part of each diagonal reaching into a rectangle inside the frame.
    fn overlap(self, rect: Bounds<Pixels>) -> Cut {
        let left = f32::from(rect.left() - self.bounds.left());
        let right = f32::from(self.bounds.right() - rect.right());
        let top = f32::from(rect.top() - self.bounds.top());
        let bottom = f32::from(self.bounds.bottom() - rect.bottom());
        Cut::new(
            (self.cut.top_left - left - top).max(0.),
            (self.cut.top_right - right - top).max(0.),
            (self.cut.bottom_right - right - bottom).max(0.),
            (self.cut.bottom_left - left - bottom).max(0.),
        )
    }
}

/// Cuts measured from the inside of the window border. Controls anchored at
/// a corner can use these to leave room for the diagonal. Unframed windows
/// and windows filling their screen have no cuts.
pub fn content_cut(window: &Window, cx: &App) -> Cut {
    Interior::of(window, cx).map_or_else(Cut::default, |frame| frame.cut)
}

/// A solid background following the inside of this window's frame. Put it
/// first in a relative box in place of a rectangular fill. Only corners
/// touching the cut are affected, including in split title bars and footers.
pub fn background(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, cx: &mut App| {
            let Some(frame) = Interior::of(window, cx) else {
                window.paint_quad(gpui::fill(bounds, color));
                return;
            };
            let rect = bounds.intersect(&frame.bounds);
            if rect.is_empty() {
                return;
            }
            if frame.overlap(rect) == Cut::default() {
                window.paint_quad(gpui::fill(rect, color));
                return;
            }
            // A row can be shorter than the cut. Clip its actual rectangle
            // instead of fitting a smaller copy of the corner to the row.
            let corners = draw::clip_to_polygon(
                &[
                    rect.origin,
                    rect.top_right(),
                    rect.bottom_right(),
                    rect.bottom_left(),
                ],
                &draw::outline(frame.bounds, 0., frame.cut),
            );
            if let Some(path) = draw::polygon(&corners, PathBuilder::fill()) {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Paint a rectangular image or other textured background up to the inside
/// of the window frame. Use each supplied rectangle as the visible bounds
/// and keep the image's original coordinates. The straight part is drawn
/// once. Only the ends with a diagonal need device-pixel strips.
pub fn paint_inside(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &App,
    mut paint: impl FnMut(Bounds<Pixels>, &mut Window),
) {
    let Some(frame) = Interior::of(window, cx) else {
        return paint(bounds, window);
    };
    let rect = bounds.intersect(&frame.bounds);
    if !rect.is_empty() {
        bands(rect, frame.overlap(rect), window.scale_factor(), |part| {
            paint(part, window);
        });
    }
}

fn bands(bounds: Bounds<Pixels>, cut: Cut, scale: f32, mut paint: impl FnMut(Bounds<Pixels>)) {
    if cut == Cut::default() {
        return paint(bounds);
    }
    let height = (f32::from(bounds.size.height) * scale).round() as i32;
    let top = (cut.top_left.max(cut.top_right) * scale).ceil() as i32;
    let bottom = height - (cut.bottom_left.max(cut.bottom_right) * scale).ceil() as i32;
    let inset = |first: f32, last: f32, row: i32| {
        let from_top = first * scale - row as f32;
        let from_bottom = last * scale - (height - row - 1) as f32;
        px(from_top.max(from_bottom).max(0.).round() / scale)
    };
    let mut y = 0;
    while y < height {
        let end = if y >= top && y < bottom {
            bottom
        } else {
            y + 1
        };
        let x0 = bounds.left() + inset(cut.top_left, cut.bottom_left, y);
        let x1 = bounds.right() - inset(cut.top_right, cut.bottom_right, y);
        if x1 > x0 {
            paint(Bounds::from_corners(
                point(x0, bounds.top() + px(y as f32 / scale)),
                point(x1, bounds.top() + px(end as f32 / scale)),
            ));
        }
        y = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_outer_end_of_a_split_strip_meets_the_window_cut() {
        let frame = Interior {
            bounds: Bounds::from_corners(point(px(1.), px(1.)), point(px(899.), px(639.))),
            cut: Cut::top_right_and_bottom_left(30.).grown(-1.),
        };
        let left = Bounds::from_corners(frame.bounds.origin, point(px(250.), px(41.)));
        let right = Bounds::from_corners(left.top_right(), point(px(899.), px(41.)));
        assert_eq!(frame.overlap(left), Cut::default());
        assert_eq!(frame.overlap(right), Cut::top_right(frame.cut.top_right));
        let footer = Bounds::from_corners(point(px(1.), px(615.)), point(px(45.), px(639.)));
        assert_eq!(
            frame.overlap(footer),
            Cut::bottom_left(frame.cut.bottom_left)
        );
        let mut parts = Vec::new();
        bands(frame.bounds, frame.cut, 2., |part| parts.push(part));
        let first = parts.first().expect("top of the image");
        let last = parts.last().expect("bottom of the image");
        assert_eq!(first.origin, frame.bounds.origin);
        assert_eq!(last.bottom_right(), frame.bounds.bottom_right());
        assert!(
            parts
                .windows(2)
                .all(|pair| pair[0].bottom() == pair[1].top())
        );
        assert_eq!(first.right(), frame.bounds.right() - px(29.5));
        assert_eq!(last.left(), frame.bounds.left() + px(29.5));
        parts.clear();
        bands(frame.bounds, Cut::default(), 2., |part| parts.push(part));
        assert_eq!(parts, [frame.bounds]);
    }
}
