//! Pictures held within a budget. A view that scrolls through thousands of pictures, a long list of thumbnails, puts
//! them under [`Recent`]: an image cache that keeps the pictures drawn last, up to a number of bytes of decoded pixels,
//! and lets the rest go from memory and from every window's atlas. An `img` with no cache above it uses GPUI's own
//! cache, which keeps every picture it ever decoded until the app quits.
//!
//! [`Recent::fitting`] also scales each picture down as it is decoded, off the main thread, so its longer side is at
//! most the size it is drawn at: a thumbnail drawn 320 points wide on a 2x screen keeps 640 pixels, not the 1280 the
//! server sent.
//!
//! ```ignore
//! // Once, where the view is made:
//! let thumbnails = Recent::fitting(64 * 1024 * 1024, 640, cx);
//! // In render, around everything that draws a thumbnail:
//! within(&thumbnails).size_full().child(list)
//! ```
//!
//! [`within`] stands in for `gpui::image_cache`, which holds its cache over its children only while they are laid out
//! and painted. A list (`list`, `uniform_list`) lays its rows out in between, while it is prepainted, so under
//! `image_cache` a picture in a list row falls through to GPUI's own cache and stays until the app quits.

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    mem,
    rc::Rc,
    sync::Arc,
};

use gpui::{
    AnyElement, AnyImageCache, App, AppContext as _, Asset as _, Bounds, Element, ElementId,
    Entity, EntityId, GlobalElementId, ImageAssetLoader, ImageCache, ImageCacheError,
    InspectorElementId, LayoutId, ParentElement, Pixels, Refineable as _, RenderImage, Resource,
    Style, StyleRefinement, Styled, Task, Window, hash,
};
use image::{Frame, RgbaImage, imageops::FilterType};

/// An image cache that keeps the pictures drawn most recently, up to a budget of decoded bytes. Stand it over a view's
/// pictures with [`within`]; every `img` below draws through it. Clones share the pictures.
///
/// Before each frame it lets go of the pictures drawn longest ago until what it holds fits the budget, so the budget
/// should hold more than one screenful: a picture drawn in the last frame is let go only when the last frame alone is
/// over budget.
#[derive(Clone)]
pub struct Recent(Entity<Pictures>);

/// What a [`Recent`] holds: how many pictures have been decoded and are kept, and their decoded bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pictures: usize,
    bytes: usize,
}

impl Held {
    /// The pictures decoded and kept.
    pub const fn pictures(&self) -> usize {
        self.pictures
    }

    /// Their pixels, four bytes each, every frame counted.
    pub const fn bytes(&self) -> usize {
        self.bytes
    }
}

impl Recent {
    /// A cache that keeps up to `bytes` of decoded pictures, each at the size it was sent.
    pub fn new(bytes: usize, cx: &mut App) -> Self {
        Self::with(bytes, None, cx)
    }

    /// A cache that keeps up to `bytes` of decoded pictures, each scaled down so its longer side is at most `side`
    /// pixels. A picture already that small is kept as it is.
    pub fn fitting(bytes: usize, side: u32, cx: &mut App) -> Self {
        Self::with(bytes, Some(side.max(1)), cx)
    }

    fn with(budget: usize, side: Option<u32>, cx: &mut App) -> Self {
        let pictures = cx.new(|_| Pictures {
            budget,
            side,
            clock: 0,
            held: HashMap::new(),
        });
        // When the last clone goes, its pictures leave every window's atlas too.
        cx.observe_release(&pictures, |pictures, cx| {
            for (_, picture) in mem::take(&mut pictures.held) {
                if let Some(image) = picture.image() {
                    cx.drop_image(image, None);
                }
            }
        })
        .detach();
        Self(pictures)
    }

    /// Starts loading `resource` before it is drawn, as the newest picture, so it is ready when a list scrolls to it.
    /// A picture already held or loading is left as it is.
    pub fn preload(&self, resource: impl Into<Resource>, cx: &mut App) {
        let resource = resource.into();
        self.0.update(cx, |pictures, cx| {
            pictures.clock += 1;
            let used = pictures.clock;
            let side = pictures.side;
            pictures
                .held
                .entry(hash(&resource))
                .or_insert_with(|| Picture::start(resource, side, used, cx));
        });
    }

    /// How many pictures it holds decoded, and their bytes.
    pub fn held(&self, cx: &App) -> Held {
        let pictures = self.0.read(cx);
        pictures
            .held
            .values()
            .filter_map(Picture::image)
            .fold(Held::default(), |held, image| Held {
                pictures: held.pictures + 1,
                bytes: held.bytes + bytes(&image),
            })
    }
}

/// Stands `cache` over the children: every `img` below draws through it, the pictures in a list's rows too.
pub fn within(cache: &Recent) -> Within {
    Within {
        cache: cache.clone(),
        style: StyleRefinement::default(),
        children: Vec::new(),
    }
}

/// The element [`within`] makes: a box like a `div` with no look of its own.
pub struct Within {
    cache: Recent,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ParentElement for Within {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Within {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Element for Within {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        // Once a frame, before anything below asks for a picture.
        self.cache
            .0
            .update(cx, |pictures, cx| pictures.trim(window, cx));
        let cache: AnyImageCache = self.cache.0.clone().into();
        let mut style = Style::default();
        style.refine(&self.style);
        let children = &mut self.children;
        window.with_image_cache(Some(cache), |window| {
            let laid: Vec<LayoutId> = children
                .iter_mut()
                .map(|child| child.request_layout(window, cx))
                .collect();
            (window.request_layout(style, laid, cx), ())
        })
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        // A list lays its rows out here, so the cache stands over this phase too.
        let cache: AnyImageCache = self.cache.0.clone().into();
        let children = &mut self.children;
        window.with_image_cache(Some(cache), |window| {
            for child in children {
                child.prepaint(window, cx);
            }
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut Self::RequestLayoutState,
        (): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let cache: AnyImageCache = self.cache.0.clone().into();
        let children = &mut self.children;
        window.with_image_cache(Some(cache), |window| {
            for child in children {
                child.paint(window, cx);
            }
        });
    }
}

/// The pictures of a [`Recent`], by the hash of where each came from.
pub struct Pictures {
    budget: usize,
    side: Option<u32>,
    /// Counts every use; a picture's `used` is the count when it was last drawn.
    clock: u64,
    held: HashMap<u64, Picture>,
}

impl Pictures {
    /// Lets go of the pictures drawn longest ago until the rest fit the budget.
    fn trim(&mut self, window: &mut Window, cx: &mut App) {
        let held: usize = self
            .held
            .values()
            .filter_map(Picture::image)
            .map(|image| bytes(&image))
            .sum();
        if held <= self.budget {
            return;
        }
        let mut decoded: Vec<(u64, u64, usize)> = self
            .held
            .iter()
            .filter_map(|(&key, picture)| {
                picture
                    .image()
                    .map(|image| (picture.used, key, bytes(&image)))
            })
            .collect();
        let mut total = held;
        decoded.sort_unstable();
        for (_, key, size) in decoded {
            if total <= self.budget {
                break;
            }
            if let Some(image) = self.held.remove(&key).and_then(|picture| picture.image()) {
                cx.drop_image(image, Some(window));
            }
            total -= size;
        }
    }
}

impl ImageCache for Pictures {
    fn load(
        &mut self,
        resource: &Resource,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        self.clock += 1;
        let used = self.clock;
        let side = self.side;
        let picture = self
            .held
            .entry(hash(resource))
            .or_insert_with(|| Picture::start(resource.clone(), side, used, cx));
        picture.used = used;
        picture.use_by(window.current_view())
    }
}

/// One picture: loading, or loaded (or failed to load).
struct Picture {
    used: u64,
    load: Rc<RefCell<Load>>,
    /// Loads the picture; dropping it stops the load.
    _task: Task<()>,
}

enum Load {
    /// The views to draw again when it is ready.
    Loading(HashSet<EntityId>),
    Loaded(Result<Arc<RenderImage>, ImageCacheError>),
}

impl Picture {
    /// Loads `resource` with GPUI's loader and, off the main thread, scales it to fit `side`.
    fn start(resource: Resource, side: Option<u32>, used: u64, cx: &mut App) -> Self {
        let loading = ImageAssetLoader::load(resource, cx);
        let decoded = cx.background_executor().spawn(async move {
            let image = loading.await?;
            Ok(side.map_or_else(|| Arc::clone(&image), |side| fit(&image, side)))
        });
        let load = Rc::new(RefCell::new(Load::Loading(HashSet::new())));
        let state = Rc::downgrade(&load);
        let task = cx.spawn(async move |cx| {
            let result = decoded.await;
            let Some(state) = state.upgrade() else {
                return;
            };
            // The borrow ends here: the views drawn again below read the picture.
            let before = mem::replace(&mut *state.borrow_mut(), Load::Loaded(result));
            if let Load::Loading(views) = before {
                cx.update(|cx| views.into_iter().for_each(|view| cx.notify(view)));
            }
        });
        Self {
            used,
            load,
            _task: task,
        }
    }

    /// The picture if it is decoded; otherwise `view` is drawn again when it is.
    fn use_by(&self, view: EntityId) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        match &mut *self.load.borrow_mut() {
            Load::Loading(views) => {
                views.insert(view);
                None
            }
            Load::Loaded(result) => Some(result.clone()),
        }
    }

    /// The decoded picture, if it loaded.
    fn image(&self) -> Option<Arc<RenderImage>> {
        match &*self.load.borrow() {
            Load::Loaded(Ok(image)) => Some(Arc::clone(image)),
            Load::Loading(_) | Load::Loaded(Err(_)) => None,
        }
    }
}

/// The bytes of every frame of `image`.
fn bytes(image: &RenderImage) -> usize {
    (0..image.frame_count())
        .filter_map(|frame| image.as_bytes(frame))
        .map(<[u8]>::len)
        .sum()
}

/// `image` scaled down so its longer side is at most `longest` pixels, every frame alike; `image` itself when it already
/// fits.
fn fit(image: &Arc<RenderImage>, longest: u32) -> Arc<RenderImage> {
    let size = image.size(0);
    let (width, height) = (pixels(size.width.0), pixels(size.height.0));
    let longer = width.max(height);
    if longer <= longest {
        return Arc::clone(image);
    }
    let scale = f64::from(longest) / f64::from(longer);
    let frames: Option<Vec<Frame>> = (0..image.frame_count())
        .map(|at| {
            let size = image.size(at);
            let (width, height) = (pixels(size.width.0), pixels(size.height.0));
            let pixels = RgbaImage::from_raw(width, height, image.as_bytes(at)?.to_vec())?;
            // GPUI keeps BGRA; scaling treats the four channels alike, so the order stays.
            let small = image::imageops::resize(
                &pixels,
                scaled(width, scale),
                scaled(height, scale),
                FilterType::Triangle,
            );
            Some(Frame::from_parts(small, 0, 0, image.delay(at)))
        })
        .collect();
    frames.map_or_else(
        || Arc::clone(image),
        |frames| Arc::new(RenderImage::new(frames)),
    )
}

fn pixels(length: i32) -> u32 {
    u32::try_from(length).unwrap_or(0)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a length scaled down from a u32 is a positive whole number of pixels"
)]
fn scaled(length: u32, scale: f64) -> u32 {
    ((f64::from(length) * scale).round() as u32).max(1)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use gpui::http_client::{AsyncBody, FakeHttpClient, Response};

    use gpui::{
        Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext, img, px,
        uniform_list,
    };

    use super::{Held, Recent, Resource, hash, within};

    /// A square picture `side` pixels wide, written as a PNG in a folder of this test's own.
    fn picture(folder: &Path, name: &str, side: u32) -> PathBuf {
        std::fs::create_dir_all(folder).expect("a folder for the pictures");
        let path = folder.join(format!("{name}.png"));
        image::RgbaImage::from_pixel(side, side, image::Rgba([200, 40, 20, 255]))
            .save(&path)
            .expect("the picture is written");
        path
    }

    /// Draws the picture `at` of `paths` under `cache`.
    struct Shows {
        cache: Recent,
        paths: Vec<PathBuf>,
        at: usize,
    }

    impl Render for Shows {
        fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
            within(&self.cache).child(img(self.paths[self.at].clone()).size(px(100.)))
        }
    }

    fn holds(cache: &Recent, path: &Path, cx: &TestAppContext) -> bool {
        cx.read(|cx| {
            let key = hash(&Resource::Path(path.into()));
            cache
                .0
                .read(cx)
                .held
                .get(&key)
                .is_some_and(|picture| picture.image().is_some())
        })
    }

    #[gpui::test]
    fn a_recent_cache_keeps_the_newest_pictures_within_its_budget(cx: &mut TestAppContext) {
        let folder =
            std::env::temp_dir().join(format!("saseon-image-recent-{}", std::process::id()));
        let paths: Vec<PathBuf> = ["a", "b", "c"]
            .iter()
            .map(|name| picture(&folder, name, 100))
            .collect();
        // Each picture is 100 x 100 x 4 = 40,000 bytes; two fit.
        let cache = cx.update(|cx| Recent::new(100_000, cx));
        let (view, cx) = cx.add_window_view(|_, _| Shows {
            cache: cache.clone(),
            paths: paths.clone(),
            at: 0,
        });
        cx.run_until_parked();
        assert_eq!(
            cx.read(|cx| cache.held(cx)),
            Held {
                pictures: 1,
                bytes: 40_000
            }
        );

        for at in [1, 2] {
            view.update(cx, |view, cx| {
                view.at = at;
                cx.notify();
            });
            cx.run_until_parked();
        }
        assert_eq!(
            cx.read(|cx| cache.held(cx)),
            Held {
                pictures: 2,
                bytes: 80_000
            }
        );
        assert!(
            !holds(&cache, &paths[0], cx),
            "the picture drawn longest ago goes"
        );
        assert!(holds(&cache, &paths[1], cx) && holds(&cache, &paths[2], cx));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[gpui::test]
    fn a_fitting_cache_keeps_each_picture_at_the_size_it_is_drawn(cx: &mut TestAppContext) {
        let folder =
            std::env::temp_dir().join(format!("saseon-image-fitting-{}", std::process::id()));
        let paths = vec![picture(&folder, "big", 100), picture(&folder, "small", 40)];
        let cache = cx.update(|cx| Recent::fitting(1 << 20, 50, cx));
        let (view, cx) = cx.add_window_view(|_, _| Shows {
            cache: cache.clone(),
            paths: paths.clone(),
            at: 0,
        });
        cx.run_until_parked();
        // 100 x 100 is scaled to 50 x 50.
        assert_eq!(
            cx.read(|cx| cache.held(cx)),
            Held {
                pictures: 1,
                bytes: 10_000
            }
        );

        view.update(cx, |view, cx| {
            view.at = 1;
            cx.notify();
        });
        cx.run_until_parked();
        // 40 x 40 already fits and is kept as it is.
        assert_eq!(
            cx.read(|cx| cache.held(cx)),
            Held {
                pictures: 2,
                bytes: 10_000 + 6_400
            }
        );
        let _ = std::fs::remove_dir_all(folder);
    }

    #[gpui::test]
    fn a_preloaded_picture_is_ready_before_it_is_drawn(cx: &mut TestAppContext) {
        let folder =
            std::env::temp_dir().join(format!("saseon-image-preload-{}", std::process::id()));
        let path = picture(&folder, "next", 20);
        let cache = cx.update(|cx| Recent::new(1 << 20, cx));
        cx.update(|cx| cache.preload(Resource::Path(path.as_path().into()), cx));
        cx.run_until_parked();
        assert!(holds(&cache, &path, cx));
        assert_eq!(
            cx.read(|cx| cache.held(cx)),
            Held {
                pictures: 1,
                bytes: 1_600
            }
        );
        let _ = std::fs::remove_dir_all(folder);
    }
    /// Draws a `uniform_list` with a picture in each row, under `cache`.
    struct Rows {
        cache: Recent,
        uris: Vec<String>,
    }

    impl Render for Rows {
        fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
            let uris = self.uris.clone();
            within(&self.cache).size_full().child(
                uniform_list("rows", uris.len(), move |rows, _, _| {
                    rows.map(|row| img(uris[row].clone()).size(px(30.)).into_any_element())
                        .collect()
                })
                .size_full(),
            )
        }
    }

    #[gpui::test]
    fn the_pictures_in_a_list_are_loaded_once_through_the_cache(cx: &mut TestAppContext) {
        // A list lays its rows out while it is prepainted. Were the cache not over that phase, each row's picture would
        // load a second time into GPUI's own cache, which keeps it until the app quits.
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(30, 30, image::Rgba([20, 120, 200, 255]))
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .expect("a PNG is written");
        let asked = Arc::new(AtomicUsize::new(0));
        let client = FakeHttpClient::create({
            let asked = Arc::clone(&asked);
            move |_| {
                asked.fetch_add(1, Ordering::Relaxed);
                let body = png.clone();
                async move {
                    Ok(Response::builder()
                        .status(200)
                        .header("content-type", "image/png")
                        .body(AsyncBody::from(body))?)
                }
            }
        });
        cx.update(|cx| cx.set_http_client(client));
        let uris: Vec<String> = ["a", "b", "c"]
            .iter()
            .map(|name| format!("https://pictures.test/{name}.png"))
            .collect();
        let cache = cx.update(|cx| Recent::new(1 << 20, cx));
        let (_, cx) = cx.add_window_view(|_, _| Rows {
            cache: cache.clone(),
            uris,
        });
        cx.run_until_parked();
        assert_eq!(
            cx.read(|cx| cache.held(cx)),
            Held {
                pictures: 3,
                bytes: 3 * 3_600
            }
        );
        assert_eq!(
            asked.load(Ordering::Relaxed),
            3,
            "each picture is asked for once"
        );
    }
}
