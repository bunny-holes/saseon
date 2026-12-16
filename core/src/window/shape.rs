//! The shape of a window on a system that cuts a window by a region and asks it where its edges are, as Windows does:
//! the plate the design draws round the window (saseon's `WindowBorder`), in the window's own physical pixels, and the
//! bands along the inside of it that resize the window. Pure geometry; the system's calls are in `saseon-os`.

use std::f32::consts::SQRT_2;

use crate::geometry::Cut;

/// Where a window's client area stands in the window, in physical pixels, and what the system lets the window do.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    /// The client area's top left corner, from the window's own.
    pub(super) origin: (i32, i32),
    /// The client area's width and height.
    pub(super) size: (i32, i32),
    /// Physical pixels to a logical one.
    pub(super) scale: f32,
    /// Maximised or full screen: the window then has no cut, and nothing resizes it.
    pub(super) fills_screen: bool,
    /// Whether the window resizes from its edges.
    pub(super) resizable: bool,
    /// How wide the band along an edge is that resizes the window.
    pub(super) band: i32,
}

/// The edge or corner a press resizes a window from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edge {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// How much less than the drawn cut the region cuts, in physical pixels. The frame's slanted line is smoothed over the
/// pixels it crosses, and a region is whole pixels: cut as drawn, it would take off every pixel the line only partly
/// covers, and the line would show in steps. A pixel less takes in every pixel the line touches; the sliver past the
/// line is drawn clear.
const SMOOTHED: i32 = 1;

/// How far along an edge from a square corner a press still takes the corner, in bands. As on the system's own frames,
/// a corner is easier to catch than the band is wide.
const CORNER_REACH: f32 = 2.;

/// A cut of `size` logical pixels in physical ones, at most half the shorter side so that two corners never cross.
fn physical(size: f32, place: &Place) -> f32 {
    let (width, height) = place.size;
    (size * place.scale).min(width.min(height) as f32 / 2.)
}

/// The window's region: the frame's plate, cut as drawn but a pixel less, in the window's own pixels, from its top left
/// corner going clockwise. A window that fills its screen is its client area whole, which also leaves out the system's
/// resize border that hangs past the screen's edge, onto the next screen.
pub(super) fn region(place: &Place, cut: Cut) -> Vec<(i32, i32)> {
    let (left, top) = place.origin;
    let (width, height) = place.size;
    let (right, bottom) = (left + width, top + height);
    let cut = if place.fills_screen {
        Cut::default()
    } else {
        cut
    };
    let [top_left, top_right, bottom_right, bottom_left] = cut.corners().map(|size| {
        if size > 0. {
            (physical(size, place).floor() as i32 - SMOOTHED).max(0)
        } else {
            0
        }
    });
    let mut corners = Vec::with_capacity(8);
    corners.push((left + top_left, top));
    corners.push((right - top_right, top));
    if top_right > 0 {
        corners.push((right, top + top_right));
    }
    corners.push((right, bottom - bottom_right));
    if bottom_right > 0 {
        corners.push((right - bottom_right, bottom));
    }
    corners.push((left + bottom_left, bottom));
    if bottom_left > 0 {
        corners.push((left, bottom - bottom_left));
    }
    if top_left > 0 {
        corners.push((left, top + top_left));
    }
    corners
}

/// The edge a press on the pixel `at`, from the client area's top left corner, resizes the window from: a band as wide
/// as `place.band` along the inside of each edge and each cut, the corners first. `None` in the rest of the window,
/// which is the app's, and everywhere in a window that does not resize or fills its screen.
pub(super) fn edge(place: &Place, cut: Cut, at: (i32, i32)) -> Option<Edge> {
    if !place.resizable || place.fills_screen {
        return None;
    }
    let (width, height) = place.size;
    let band = place.band as f32;
    let reach = band * CORNER_REACH;
    // From the middle of the pixel to each edge.
    let (x, y) = (at.0 as f32 + 0.5, at.1 as f32 + 0.5);
    let (left, top) = (x, y);
    let (right, bottom) = (width as f32 - x, height as f32 - y);
    let [top_left, top_right, bottom_right, bottom_left] = cut
        .corners()
        .map(|size| if size > 0. { physical(size, place) } else { 0. });
    // A cut corner is caught along its slant; a square one within reach of it along either of its edges.
    let caught = |cut: f32, across: f32, down: f32| {
        if cut > 0. {
            (across + down - cut) / SQRT_2 < band
        } else {
            (across < band && down < reach) || (down < band && across < reach)
        }
    };
    [
        (caught(top_left, left, top), Edge::TopLeft),
        (caught(top_right, right, top), Edge::TopRight),
        (caught(bottom_right, right, bottom), Edge::BottomRight),
        (caught(bottom_left, left, bottom), Edge::BottomLeft),
        (top < band, Edge::Top),
        (bottom < band, Edge::Bottom),
        (left < band, Edge::Left),
        (right < band, Edge::Right),
    ]
    .into_iter()
    .find_map(|(on, edge)| on.then_some(edge))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The cut of saseon's window, which the shapes here are tried with.
    const WINDOW_CUT: f32 = 30.;

    /// A window that resizes, at `scale`, with the resize border Windows keeps at that scale: GPUI leaves it at the
    /// left, the right and the bottom of the client area.
    fn windowed(size: (i32, i32), scale: f32) -> Place {
        let border = (8. * scale).round() as i32;
        Place {
            origin: (border, 0),
            size,
            scale,
            fills_screen: false,
            resizable: true,
            band: border,
        }
    }

    fn written(corners: &[(i32, i32)]) -> String {
        corners
            .iter()
            .map(|(x, y)| format!("{x},{y}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn the_region_is_the_plate_a_pixel_wider_at_each_cut() {
        let desk = Cut::top_right_and_bottom_left(WINDOW_CUT);
        let cases = [
            ("desk 1312x841 at 100%", windowed((1312, 841), 1.), desk),
            ("desk at 125%", windowed((1640, 1051), 1.25), desk),
            ("desk at 150%", windowed((1968, 1262), 1.5), desk),
            ("desk at 175%", windowed((2296, 1472), 1.75), desk),
            ("desk at 200%", windowed((2624, 1682), 2.), desk),
            (
                "desk maximised at 150%, the border past the screen on every side",
                Place {
                    origin: (12, 12),
                    size: (2560, 1392),
                    fills_screen: true,
                    ..windowed((0, 0), 1.5)
                },
                desk,
            ),
            (
                "desk full screen at 100%, no border",
                Place {
                    origin: (0, 0),
                    size: (1920, 1080),
                    fills_screen: true,
                    resizable: false,
                    ..windowed((0, 0), 1.)
                },
                desk,
            ),
            (
                "picture in picture at 150%",
                windowed((480, 270), 1.5),
                Cut::top_right(16.),
            ),
            (
                "pop-up at 100%, no border",
                Place {
                    origin: (0, 0),
                    resizable: false,
                    ..windowed((360, 120), 1.)
                },
                desk,
            ),
            (
                "a window shorter than two cuts",
                windowed((80, 40), 1.),
                desk,
            ),
            (
                "a button's cut, at the bottom right",
                windowed((200, 100), 1.),
                Cut::bottom_right(10.),
            ),
        ];
        let text = cases
            .iter()
            .map(|(name, place, cut)| format!("{name}\n  {}", written(&region(place, *cut))))
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!(text);
    }

    /// The drawn slant crosses the pixels it smooths; the region's slant runs a pixel further out along the edge, so it
    /// takes them all in and stays within two pixels of the line.
    #[test]
    fn the_region_takes_in_the_whole_slanted_line() {
        for scale in [1., 1.25, 1.5, 1.75, 2., 2.25, 2.5, 3.] {
            let place = windowed((2000, 1200), scale);
            // The slant runs from the top edge to the right edge: its second corner is the cut's length down.
            let corners = region(&place, Cut::top_right(WINDOW_CUT));
            let (_, cut) = corners[2];
            let past = WINDOW_CUT * scale - cut as f32;
            assert!((1. ..2.).contains(&past), "{scale}: {past}");
        }
    }

    /// The bands that resize, drawn as the edges they pull: `-` the top and bottom, `|` the sides, `\` and `/` the
    /// corners, `.` the app's, and a blank past the drawn cut.
    #[test]
    fn the_bands_along_the_inside_resize_the_window() {
        let place = Place {
            origin: (4, 0),
            size: (72, 40),
            scale: 1.,
            fills_screen: false,
            resizable: true,
            band: 4,
        };
        let cut = Cut::top_right_and_bottom_left(12.);
        let mut map = String::new();
        for y in 0..place.size.1 {
            for x in 0..place.size.0 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let outside =
                    (place.size.0 as f32 - fx) + fy < 12. || fx + (place.size.1 as f32 - fy) < 12.;
                map.push(if outside {
                    ' '
                } else {
                    match edge(&place, cut, (x, y)) {
                        None => '.',
                        Some(Edge::Top | Edge::Bottom) => '-',
                        Some(Edge::Left | Edge::Right) => '|',
                        Some(Edge::TopLeft | Edge::BottomRight) => '\\',
                        Some(Edge::TopRight | Edge::BottomLeft) => '/',
                    }
                });
            }
            map.push('\n');
        }
        insta::assert_snapshot!(map);
    }

    #[test]
    fn a_window_that_fills_its_screen_or_does_not_resize_is_all_the_apps() {
        let cut = Cut::top_right_and_bottom_left(WINDOW_CUT);
        for place in [
            Place {
                fills_screen: true,
                ..windowed((800, 600), 1.)
            },
            Place {
                resizable: false,
                ..windowed((800, 600), 1.)
            },
        ] {
            for at in [(0, 0), (799, 0), (0, 599), (799, 599), (400, 1), (1, 300)] {
                assert_eq!(edge(&place, cut, at), None, "{place:?} {at:?}");
            }
        }
    }
}
