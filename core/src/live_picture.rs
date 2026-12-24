//! A picture that changes in parts while it is shown: what another computer, a camera or a game draws. `img` takes a
//! whole new picture each time; here the app gives the picture as [`Tile`]s, and one that is a clone of a tile shown
//! before is drawn from the window's atlas without being uploaded again. The tiles that are gone leave the atlas.
//!
//! [`LivePicture`] draws all of it as large as its box holds, centred, without changing its shape. Where the box has
//! exactly the picture's pixels each is drawn as one, so a picture made for the box is sharp. The state says which pixel
//! of the picture a place in the window is on ([`LivePictureState::pixel_at`]), and what the pointer looks like over
//! it ([`Pointer`]): the system's own, none, or one the app gives, which is drawn in its place.
//!
//! ```ignore
//! // Once, where the view is made:
//! let screen = cx.new(|cx| LivePictureState::new(window, cx));
//! // Each time it changes, with clones of the tiles that did not:
//! screen.update(cx, |screen, cx| screen.show(Picture::new(1920, 1080, tiles), cx));
//! // In render:
//! LivePicture::new("screen", &screen).size_full()
//! ```

use std::collections::HashSet;
use std::sync::Arc;

use gpui::{
    App, Bounds, Context, Corners, ElementId, Entity, InteractiveElement as _, IntoElement,
    MouseMoveEvent, ParentElement as _, Pixels, Point, RenderImage, RenderOnce, Size,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, canvas, div, point, px, size,
};
use gpui_base::StyledExt as _;
use image::{Frame, RgbaImage};
use saseon_os::pointer::{self, Hidden};

/// A rectangle of a picture. Clones share its pixels, and a picture that holds a clone of a tile shown before does not
/// upload it again. Two are equal when one is a clone of the other, whatever their pixels are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    left: u32,
    top: u32,
    size: Size<u32>,
    image: Arc<RenderImage>,
}

impl Tile {
    /// The tile `left` and `top` pixels into the picture, of `width` by `height` pixels. `bgra` has blue, green, red and
    /// an alpha the colours are not multiplied by for each pixel, row after row. None when it has more or fewer.
    pub fn new(left: u32, top: u32, width: u32, height: u32, bgra: &[u8]) -> Option<Self> {
        Some(Self {
            left,
            top,
            size: size(width, height),
            image: edged(width, height, bgra)?,
        })
    }
}

/// A picture of `width` by `height` pixels, as the tiles that cover it. Where none does, nothing is drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    width: u32,
    height: u32,
    tiles: Vec<Tile>,
}

impl Picture {
    /// The picture that `tiles` make. They should not overlap.
    pub fn new(width: u32, height: u32, tiles: Vec<Tile>) -> Self {
        Self {
            width,
            height,
            tiles,
        }
    }
}

/// What the pointer looks like over a [`LivePicture`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Pointer {
    /// The system's arrow.
    #[default]
    System,
    /// None: whatever is shown has no pointer, or draws it itself.
    Hidden,
    /// This one, as large to the picture as it is to the pointer's own screen. The system's is hidden meanwhile; where
    /// it cannot be, on X11 and Wayland, it stays and this one is not drawn.
    Drawn(PointerShape),
}

/// A pointer an app draws. Clones share its pixels, and are equal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PointerShape {
    tip: Point<u32>,
    size: Size<u32>,
    image: Arc<RenderImage>,
}

impl PointerShape {
    /// A pointer of `width` by `height` pixels that points with the pixel at `tip`. `bgra` is as for [`Tile::new`], and
    /// so is what comes back.
    pub fn new(width: u32, height: u32, tip: Point<u32>, bgra: &[u8]) -> Option<Self> {
        Some(Self {
            tip,
            size: size(width, height),
            image: edged(width, height, bgra)?,
        })
    }
}

/// The pixels as a picture with one more on each side, the same as the one beside it. The atlas puts pictures side by
/// side, and one drawn larger or smaller takes in half a pixel past its edge: that half is its own colour this way, not
/// the neighbour's, so tiles meet with no line between them. None unless `bgra` has `width` by `height` pixels.
fn edged(width: u32, height: u32, bgra: &[u8]) -> Option<Arc<RenderImage>> {
    let side = |pixels: u32| usize::try_from(pixels).ok().filter(|pixels| *pixels > 0);
    let (across, down) = (side(width)?, side(height)?);
    let row = across.checked_mul(4)?;
    if bgra.len() != row.checked_mul(down)? {
        return None;
    }
    let mut pixels = Vec::with_capacity((row + 8) * (down + 2));
    for line in std::iter::once(0).chain(0..down).chain([down - 1]) {
        let line = &bgra[line * row..][..row];
        pixels.extend_from_slice(&line[..4]);
        pixels.extend_from_slice(line);
        pixels.extend_from_slice(&line[row - 4..]);
    }
    // GPUI keeps its pictures blue first, whatever the buffer's type says.
    let pixels = RgbaImage::from_raw(width + 2, height + 2, pixels)?;
    Some(Arc::new(RenderImage::new([Frame::new(pixels)])))
}

/// What a [`LivePicture`] shows, and where it stands in the window. An app keeps it for as long as it shows one.
pub struct LivePictureState {
    picture: Option<Picture>,
    pointer: Pointer,
    /// Where the whole picture was painted last.
    painted: Option<Bounds<Pixels>>,
    /// The mouse is over the picture, in the window at the front.
    under_mouse: bool,
    /// The system's pointer, while this one stands in for it.
    hidden: Option<Hidden>,
}

impl LivePictureState {
    /// Nothing to show yet, in `window`.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // The system's pointer comes back when the window goes to the back, whatever is under it.
        cx.observe_window_activation(window, |state: &mut Self, window, cx| {
            if !window.is_window_active() {
                state.mouse(false, cx);
            }
        })
        .detach();
        cx.on_release(|state, cx| {
            drop_images(state.images(), cx);
        })
        .detach();
        Self {
            picture: None,
            pointer: Pointer::System,
            painted: None,
            under_mouse: false,
            hidden: None,
        }
    }

    /// Shows `picture` from the next frame on. The tiles that are in it no more leave the window's atlas.
    pub fn show(&mut self, picture: Picture, cx: &mut Context<Self>) {
        self.replace(cx, |state| state.picture = Some(picture));
    }

    /// Shows nothing any more.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.replace(cx, |state| {
            state.picture = None;
            state.painted = None;
        });
    }

    /// What the pointer looks like over the picture from now on.
    pub fn set_pointer(&mut self, pointer: Pointer, cx: &mut Context<Self>) {
        self.replace(cx, |state| state.pointer = pointer);
        self.settle();
    }

    /// The pixel of the picture under `position` in the window, or the nearest one when that is beside the picture, as
    /// a drag that went past it is. None before the picture was drawn.
    pub fn pixel_at(&self, position: Point<Pixels>) -> Option<Point<u32>> {
        let painted = self.painted?;
        let Picture { width, height, .. } = self.picture.as_ref()?;
        let along = |from: Pixels, start: Pixels, length: Pixels, pixels: u32| {
            let part = ((from - start) / length).clamp(0., 1.);
            // The far edge is the last pixel's, not one past it.
            ((f64::from(part) * f64::from(pixels)) as u32).min(pixels - 1)
        };
        Some(point(
            along(position.x, painted.origin.x, painted.size.width, *width),
            along(position.y, painted.origin.y, painted.size.height, *height),
        ))
    }

    /// Changes what is shown, and lets go of the images that nothing here holds after it.
    fn replace(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Self)) {
        let before = self.images();
        change(self);
        let kept: HashSet<_> = self.images().iter().map(|image| image.id).collect();
        let gone = before.into_iter().filter(|image| !kept.contains(&image.id));
        drop_images(gone.collect(), cx);
        cx.notify();
    }

    fn images(&self) -> Vec<Arc<RenderImage>> {
        let tiles = self.picture.iter().flat_map(|picture| &picture.tiles);
        let pointer = match &self.pointer {
            Pointer::Drawn(shape) => Some(&shape.image),
            Pointer::System | Pointer::Hidden => None,
        };
        tiles
            .map(|tile| &tile.image)
            .chain(pointer)
            .cloned()
            .collect()
    }

    fn mouse(&mut self, over: bool, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.under_mouse, over) != over {
            self.settle();
            cx.notify();
        }
    }

    /// Hides the system's pointer, or gives it back, as it should be now.
    fn settle(&mut self) {
        let stands_in = self.under_mouse && !matches!(self.pointer, Pointer::System);
        if !stands_in {
            self.hidden = None;
        } else if self.hidden.is_none() {
            self.hidden = pointer::hide();
        }
    }

    /// The pointer to draw, when it is this one's to draw.
    fn drawn_pointer(&self) -> Option<PointerShape> {
        match &self.pointer {
            Pointer::Drawn(shape) if self.under_mouse && pointer::CAN_HIDE => Some(shape.clone()),
            _ => None,
        }
    }
}

fn drop_images(images: Vec<Arc<RenderImage>>, cx: &mut App) {
    for image in images {
        cx.drop_image(image, None);
    }
}

/// Draws what a [`LivePictureState`] shows. It has the size its style gives it.
#[derive(IntoElement)]
pub struct LivePicture {
    id: ElementId,
    state: Entity<LivePictureState>,
    style: StyleRefinement,
}

impl LivePicture {
    /// The picture of `state`.
    pub fn new(id: impl Into<ElementId>, state: &Entity<LivePictureState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for LivePicture {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for LivePicture {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let hovered = self.state.clone();
        let state = self.state;
        div()
            .id(self.id)
            .refine_style(&self.style)
            .overflow_hidden()
            .on_hover(move |over, _, cx| {
                hovered.update(cx, |state, cx| state.mouse(*over, cx));
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, cx| paint(&state, bounds, window, cx),
                )
                .size_full(),
            )
    }
}

fn paint(
    state: &Entity<LivePictureState>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(picture) = state.read(cx).picture.clone() else {
        return;
    };
    let device = window.scale_factor();
    let painted = fitted(bounds, picture.width, picture.height, device);
    state.update(cx, |state, _| state.painted = Some(painted));
    // Points for each pixel of the picture.
    let scale = painted.size.width / px(picture.width as f32);
    for tile in &picture.tiles {
        // Each edge is on a pixel of the window, so two tiles side by side share it with no gap between.
        let edge = |start: Pixels, pixels: u32| {
            px((f32::from(start + px(pixels as f32) * scale) * device).round() / device)
        };
        let (left, top) = (painted.origin.x, painted.origin.y);
        let bounds = Bounds::from_corners(
            point(edge(left, tile.left), edge(top, tile.top)),
            point(
                edge(left, tile.left + tile.size.width),
                edge(top, tile.top + tile.size.height),
            ),
        );
        paint_edged(bounds, tile.size, &tile.image, window);
    }
    if let Some(shape) = state.read(cx).drawn_pointer() {
        let tip = shape.tip.map(|pixels| px(pixels as f32 * scale));
        let bounds = Bounds::new(
            window.mouse_position() - tip,
            shape.size.map(|side| px(side as f32 * scale)),
        );
        paint_edged(bounds, shape.size, &shape.image, window);
        let state = state.clone();
        window.on_mouse_event(move |_: &MouseMoveEvent, _, _, cx| {
            state.update(cx, |_, cx| cx.notify());
        });
    }
}

/// Paints the `pixels` of an [`edged`] picture into `bounds`, its edge just outside them where it is not seen.
fn paint_edged(
    bounds: Bounds<Pixels>,
    pixels: Size<u32>,
    image: &Arc<RenderImage>,
    window: &mut Window,
) {
    let edge = size(
        bounds.size.width / pixels.width as f32,
        bounds.size.height / pixels.height as f32,
    );
    let with_edge = Bounds::from_corners(
        bounds.origin - point(edge.width, edge.height),
        bounds.bottom_right() + point(edge.width, edge.height),
    );
    // It fails only when the atlas has no room left, and then the frame goes without this part.
    let _ = window.paint_image(
        bounds,
        with_edge,
        Corners::default(),
        Arc::clone(image),
        0,
        false,
    );
}

/// The largest box of the picture's shape inside `bounds`, in the middle of it, on the window's pixels. `device` is how
/// many of them a point has.
fn fitted(bounds: Bounds<Pixels>, width: u32, height: u32, device: f32) -> Bounds<Pixels> {
    let (width, height) = (width as f32, height as f32);
    let fits = (f32::from(bounds.size.width) / width).min(f32::from(bounds.size.height) / height);
    // A box a pixel or two off the picture's size shows it at its own, rather than all of it a little blurred.
    let each = fits * device;
    let scale = if (each - 1.).abs() * width.max(height) <= 2. {
        1. / device
    } else {
        fits
    };
    let size: Size<Pixels> = size(px(width * scale), px(height * scale));
    let on_pixel =
        |start: Pixels, room: Pixels| px((f32::from(start + room / 2.) * device).round() / device);
    Bounds::new(
        point(
            on_pixel(bounds.origin.x, bounds.size.width - size.width),
            on_pixel(bounds.origin.y, bounds.size.height - size.height),
        ),
        size,
    )
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Modifiers, Render, TestAppContext, VisualTestContext};

    use super::*;

    const RED: [u8; 4] = [0, 0, 0xff, 0xff];

    fn tile(left: u32, top: u32, side: u32) -> Tile {
        let pixels = RED.repeat((side * side) as usize);
        Tile::new(left, top, side, side, &pixels).expect("as many pixels as it says")
    }

    fn arrow() -> PointerShape {
        PointerShape::new(4, 6, point(1, 2), &RED.repeat(4 * 6)).expect("as many pixels as it says")
    }

    /// A picture in a box of 100 by 60 points, 20 from the left and 10 from the top.
    struct Shows(Entity<LivePictureState>);

    impl Render for Shows {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .pl(px(20.))
                .pt(px(10.))
                .child(LivePicture::new("picture", &self.0).w(px(100.)).h(px(60.)))
        }
    }

    fn shows(cx: &mut TestAppContext) -> (Entity<LivePictureState>, VisualTestContext) {
        let (view, window) = cx.add_window_view(|window, cx| {
            window.activate_window();
            Shows(cx.new(|cx| LivePictureState::new(window, cx)))
        });
        let state = view.read_with(window, |view, _| view.0.clone());
        let window = window.clone();
        window.run_until_parked();
        (state, window)
    }

    fn show(state: &Entity<LivePictureState>, picture: Picture, window: &mut VisualTestContext) {
        state.update(window, |state, cx| state.show(picture, cx));
        window.run_until_parked();
    }

    fn in_atlas(image: &Arc<RenderImage>, window: &mut VisualTestContext) -> bool {
        let id = image.id;
        window.update(|window, _| window.has_image_frame_atlas_entry(id, 0))
    }

    #[test]
    fn a_tile_has_as_many_pixels_as_it_says() {
        assert!(Tile::new(0, 0, 2, 2, &[0; 16]).is_some());
        assert!(Tile::new(0, 0, 2, 2, &[0; 12]).is_none());
        assert!(Tile::new(0, 0, 2, 2, &[0; 20]).is_none());
        assert!(Tile::new(0, 0, 0, 2, &[]).is_none());
        let one = tile(0, 0, 2);
        assert_eq!(one, one.clone());
        assert_ne!(one, tile(0, 0, 2), "the same pixels are another tile");
    }

    #[test]
    fn a_tile_goes_to_the_atlas_with_its_edge_once_more_around_it() {
        // One row: a red pixel and a blue one.
        let blue = [0xff, 0, 0, 0xff];
        let tile = Tile::new(0, 0, 2, 1, &[RED, blue].concat()).expect("two pixels");
        let row = [RED, RED, blue, blue].concat();
        assert_eq!(
            tile.image.as_bytes(0),
            Some(row.repeat(3).as_slice()),
            "four wide and three high"
        );
    }

    #[test]
    fn a_picture_keeps_its_shape_in_the_middle_of_its_box() {
        let area = |left, top, width, height| {
            Bounds::new(point(px(left), px(top)), size(px(width), px(height)))
        };
        // Wider than the picture, and higher.
        assert_eq!(
            fitted(area(0., 0., 400., 100.), 200, 100, 1.),
            area(100., 0., 200., 100.)
        );
        assert_eq!(
            fitted(area(10., 10., 100., 100.), 200, 100, 1.),
            area(10., 35., 100., 50.)
        );
        // Exactly the pixels of a window with two for each point, and one point off: each pixel stays one.
        assert_eq!(
            fitted(area(0., 0., 100., 50.), 200, 100, 2.),
            area(0., 0., 100., 50.)
        );
        assert_eq!(
            fitted(area(0., 0., 101., 51.), 200, 100, 2.),
            area(0.5, 0.5, 100., 50.)
        );
    }

    #[gpui::test]
    fn a_tile_shown_again_stays_and_one_that_is_gone_leaves(cx: &mut TestAppContext) {
        let (state, mut window) = shows(cx);
        let (left, right) = (tile(0, 0, 50), tile(50, 0, 50));
        let first = Picture::new(100, 50, vec![left.clone(), right.clone()]);
        show(&state, first, &mut window);
        assert!(in_atlas(&left.image, &mut window));
        assert!(in_atlas(&right.image, &mut window));

        let changed = tile(50, 0, 50);
        let second = Picture::new(100, 50, vec![left.clone(), changed.clone()]);
        show(&state, second, &mut window);
        // The frame before is let go with the one after it.
        window.update(|window, _| window.refresh());
        window.run_until_parked();
        assert!(
            in_atlas(&left.image, &mut window),
            "it was not uploaded again"
        );
        assert!(in_atlas(&changed.image, &mut window));
        assert!(!in_atlas(&right.image, &mut window));

        state.update(&mut window, LivePictureState::clear);
        window.run_until_parked();
        window.update(|window, _| window.refresh());
        window.run_until_parked();
        assert!(!in_atlas(&left.image, &mut window));
    }

    #[gpui::test]
    fn a_place_in_the_window_is_a_pixel_of_the_picture(cx: &mut TestAppContext) {
        let (state, mut window) = shows(cx);
        let at = |x: f32, y: f32, window: &mut VisualTestContext| {
            state.read_with(window, |state, _| state.pixel_at(point(px(x), px(y))))
        };
        assert_eq!(at(30., 20., &mut window), None, "nothing is drawn yet");

        // 200 by 100 in a box of 100 by 60: half as large, 5 points below the box's top.
        show(
            &state,
            Picture::new(200, 100, vec![tile(0, 0, 100)]),
            &mut window,
        );

        assert_eq!(at(20., 15., &mut window), Some(point(0, 0)));
        assert_eq!(at(70., 40., &mut window), Some(point(100, 50)));
        assert_eq!(
            at(500., 500., &mut window),
            Some(point(199, 99)),
            "the nearest one"
        );
        assert_eq!(at(0., 0., &mut window), Some(point(0, 0)));
    }

    /// The system's pointer is the test's own only on paper: what is asked is which one is drawn.
    #[gpui::test]
    fn a_pointer_of_its_own_is_drawn_while_the_mouse_is_over_the_picture(cx: &mut TestAppContext) {
        let (state, mut window) = shows(cx);
        show(
            &state,
            Picture::new(200, 100, vec![tile(0, 0, 100)]),
            &mut window,
        );
        let shape = arrow();
        state.update(&mut window, |state, cx| {
            state.set_pointer(Pointer::Drawn(shape.clone()), cx);
        });
        window.run_until_parked();
        assert!(
            !in_atlas(&shape.image, &mut window),
            "the mouse is elsewhere"
        );

        window.simulate_mouse_move(point(px(60.), px(40.)), None, Modifiers::none());
        window.run_until_parked();
        assert_eq!(in_atlas(&shape.image, &mut window), pointer::CAN_HIDE);

        for other in [Pointer::System, Pointer::Hidden] {
            state.update(&mut window, |state, cx| state.set_pointer(other, cx));
            assert!(
                state
                    .read_with(&window, |state, _| state.drawn_pointer())
                    .is_none()
            );
        }
    }
}
