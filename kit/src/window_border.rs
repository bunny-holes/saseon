// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/window_border.rs, which took it from Zed's
// crates/gpui/examples/window_shadow.rs.
// Changed by saseon: kept what finds the edge a press resizes the window from and the cursor over each edge
// (`client_frame_insets`, `resize_edge`, `resize_hit_zones`, `cursor_style_for_resize_edge`), and a `resize_on_press`
// for the frame's mouse down, which is the body of Kit's `on_mouse_down` on its backdrop. Removed the element itself,
// its shadow and its rounded corners, which are Kit's design: saseon draws its own frame. The zones' origin is a
// parameter. Wrote the docs again.

//! Where a window that draws its own frame (client decorations, on X11 and Wayland) is resized from: a band along the
//! inside and the outside of the frame's edge, the corners first, with the cursor that says which way.

use gpui::{
    AnyElement, App, CursorStyle, Decorations, Edges, IntoElement, Pixels, Point, ResizeEdge, Size,
    Styled as _, Tiling, Window, div, point, px,
};

/// How far a frame stands in from the window's edge on each side that is not tiled against another window or the
/// screen: the room it leaves for its shadow.
pub fn client_frame_insets(shadow_size: Pixels, tiling: &Tiling) -> Edges<Pixels> {
    let mut insets = Edges::all(shadow_size);
    if tiling.top {
        insets.top = px(0.0);
    }
    if tiling.bottom {
        insets.bottom = px(0.0);
    }
    if tiling.left {
        insets.left = px(0.0);
    }
    if tiling.right {
        insets.right = px(0.0);
    }
    insets
}

/// The cursor over a band that resizes from `edge`.
pub fn cursor_style_for_resize_edge(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

/// Starts resizing the window when a press at the pointer is on a band of its frame's edge, `hit_size` either side of
/// the frame `shadow_size` in from the window's edge, and says whether it did. Only for a resizable window that draws
/// its own frame and is not tiled on every side.
pub fn resize_on_press(
    shadow_size: Pixels,
    hit_size: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let Decorations::Client { tiling } = window.window_decorations() else {
        return false;
    };
    if !window.is_resizable() || (tiling.top && tiling.bottom && tiling.left && tiling.right) {
        return false;
    }
    let size = window.window_bounds().get_bounds().size;
    let insets = client_frame_insets(shadow_size, &tiling);
    let Some(edge) = resize_edge(window.mouse_position(), size, insets, &tiling, hit_size) else {
        return false;
    };
    gpui_base::TextSelection::end(window, cx);
    cx.stop_active_drag(window);
    cx.stop_propagation();
    window.start_window_resize(edge);
    true
}

/// An element with no look for each band of the frame's edge, which only sets the cursor; a press on it is resized from
/// by [`resize_on_press`]. Each stands where it is, less `origin`, the corner of the box they are laid out in.
pub fn resize_hit_zones(
    window_size: Size<Pixels>,
    shadow_size: Pixels,
    hit_size: Pixels,
    tiling: &Tiling,
    origin: Point<Pixels>,
) -> Vec<AnyElement> {
    if tiling.top && tiling.bottom && tiling.left && tiling.right {
        return Vec::new();
    }

    let insets = client_frame_insets(shadow_size, tiling);
    let inner_left = insets.left;
    let inner_right = window_size.width - insets.right;
    let inner_top = insets.top;
    let inner_bottom = window_size.height - insets.bottom;
    let band = hit_size + hit_size;
    let span_x = inner_right - inner_left + band;
    let span_y = inner_bottom - inner_top + band;

    let mut zones: Vec<AnyElement> = Vec::new();

    let mut push_zone = |edge: ResizeEdge, at: Point<Pixels>, zone_size: Size<Pixels>| {
        let at = at - origin;
        zones.push(
            div()
                .absolute()
                .left(at.x)
                .top(at.y)
                .w(zone_size.width)
                .h(zone_size.height)
                .cursor(cursor_style_for_resize_edge(edge))
                .into_any_element(),
        );
    };

    if !tiling.top {
        push_zone(
            ResizeEdge::Top,
            point(inner_left - hit_size, inner_top - hit_size),
            Size::new(span_x, band),
        );
    }
    if !tiling.bottom {
        push_zone(
            ResizeEdge::Bottom,
            point(inner_left - hit_size, inner_bottom - hit_size),
            Size::new(span_x, band),
        );
    }
    if !tiling.left {
        push_zone(
            ResizeEdge::Left,
            point(inner_left - hit_size, inner_top - hit_size),
            Size::new(band, span_y),
        );
    }
    if !tiling.right {
        push_zone(
            ResizeEdge::Right,
            point(inner_right - hit_size, inner_top - hit_size),
            Size::new(band, span_y),
        );
    }

    // After the edges, so the corners take the pointer where they overlap.
    if !tiling.top && !tiling.left {
        push_zone(
            ResizeEdge::TopLeft,
            point(inner_left - hit_size, inner_top - hit_size),
            Size::new(band, band),
        );
    }
    if !tiling.top && !tiling.right {
        push_zone(
            ResizeEdge::TopRight,
            point(inner_right - hit_size, inner_top - hit_size),
            Size::new(band, band),
        );
    }
    if !tiling.bottom && !tiling.left {
        push_zone(
            ResizeEdge::BottomLeft,
            point(inner_left - hit_size, inner_bottom - hit_size),
            Size::new(band, band),
        );
    }
    if !tiling.bottom && !tiling.right {
        push_zone(
            ResizeEdge::BottomRight,
            point(inner_right - hit_size, inner_bottom - hit_size),
            Size::new(band, band),
        );
    }

    zones
}

/// The edge a press at `pos` resizes from: on a band `hit_size` either side of the frame, `insets` in from the
/// window's edges, along that edge only. A corner wins over the edges it joins; a tiled side has no band.
pub fn resize_edge(
    pos: Point<Pixels>,
    size: Size<Pixels>,
    insets: Edges<Pixels>,
    tiling: &Tiling,
    hit_size: Pixels,
) -> Option<ResizeEdge> {
    let inner_left = insets.left;
    let inner_right = size.width - insets.right;
    let inner_top = insets.top;
    let inner_bottom = size.height - insets.bottom;

    let on_left = pos.x >= inner_left - hit_size
        && pos.x <= inner_left + hit_size
        && pos.y >= inner_top - hit_size
        && pos.y <= inner_bottom + hit_size;
    let on_right = pos.x >= inner_right - hit_size
        && pos.x <= inner_right + hit_size
        && pos.y >= inner_top - hit_size
        && pos.y <= inner_bottom + hit_size;
    let on_top = pos.y >= inner_top - hit_size
        && pos.y <= inner_top + hit_size
        && pos.x >= inner_left - hit_size
        && pos.x <= inner_right + hit_size;
    let on_bottom = pos.y >= inner_bottom - hit_size
        && pos.y <= inner_bottom + hit_size
        && pos.x >= inner_left - hit_size
        && pos.x <= inner_right + hit_size;

    if !tiling.top && !tiling.left && on_top && on_left {
        return Some(ResizeEdge::TopLeft);
    }
    if !tiling.top && !tiling.right && on_top && on_right {
        return Some(ResizeEdge::TopRight);
    }
    if !tiling.bottom && !tiling.left && on_bottom && on_left {
        return Some(ResizeEdge::BottomLeft);
    }
    if !tiling.bottom && !tiling.right && on_bottom && on_right {
        return Some(ResizeEdge::BottomRight);
    }
    if !tiling.top && on_top {
        return Some(ResizeEdge::Top);
    }
    if !tiling.bottom && on_bottom {
        return Some(ResizeEdge::Bottom);
    }
    if !tiling.left && on_left {
        return Some(ResizeEdge::Left);
    }
    if !tiling.right && on_right {
        return Some(ResizeEdge::Right);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(w: f32, h: f32) -> Size<Pixels> {
        Size::new(px(w), px(h))
    }

    #[test]
    fn a_press_near_the_edge_resizes_from_it_and_a_corner_wins() {
        let tiling = Tiling::default();
        let insets = client_frame_insets(px(0.), &tiling);
        let edge = |x: f32, y: f32| {
            resize_edge(
                point(px(x), px(y)),
                size(400., 300.),
                insets,
                &tiling,
                px(4.),
            )
        };
        assert_eq!(edge(2., 150.), Some(ResizeEdge::Left));
        assert_eq!(edge(398., 150.), Some(ResizeEdge::Right));
        assert_eq!(edge(200., 1.), Some(ResizeEdge::Top));
        assert_eq!(edge(200., 299.), Some(ResizeEdge::Bottom));
        assert_eq!(edge(1., 1.), Some(ResizeEdge::TopLeft));
        assert_eq!(edge(399., 299.), Some(ResizeEdge::BottomRight));
        assert_eq!(edge(200., 150.), None);
        assert_eq!(edge(10., 150.), None);
    }

    #[test]
    fn a_tiled_side_has_no_band() {
        let tiling = Tiling {
            left: true,
            ..Tiling::default()
        };
        let insets = client_frame_insets(px(10.), &tiling);
        assert_eq!(insets.left, px(0.));
        assert_eq!(insets.right, px(10.));
        let edge = |x: f32, y: f32| {
            resize_edge(
                point(px(x), px(y)),
                size(400., 300.),
                insets,
                &tiling,
                px(4.),
            )
        };
        assert_eq!(edge(1., 150.), None);
        assert_eq!(edge(10., 10.), Some(ResizeEdge::Top));
        assert_eq!(edge(390., 150.), Some(ResizeEdge::Right));
        assert_eq!(
            resize_hit_zones(
                size(400., 300.),
                px(10.),
                px(4.),
                &tiling,
                point(px(0.), px(0.))
            )
            .len(),
            5
        );
    }
}
