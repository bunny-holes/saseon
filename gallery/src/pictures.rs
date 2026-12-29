//! The macOS pictures: the gallery drawn headless with Metal and CoreText, the renderer and text system its window uses,
//! in both looks, into `target/shots/`. They are drawn for the last comparison (`cargo xtask compare`, which puts the
//! base's and this checkout's side by side) and, at a release, for saseon.xiyo.dev (`cargo xtask shots macos`).

use std::ffi::OsStr;
use std::fs;
use std::num::NonZero;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use image::{Rgba, RgbaImage, imageops};
use saseon::assets::Assets;
use saseon::theme::{Theme, ThemeMode};
use saseon::{
    AnyView, AppContext as _, Context, HeadlessAppContext, IntoElement, Render, Window, px, size,
};

use crate::gallery::Gallery;
use crate::groups::Group;
use crate::parts::{Demo, Part};
use crate::screens::Screen;
use crate::{WINDOW, scheme};

/// Draws what `build` gives in a window of `room` with no window, in `look`, and keeps it at `path`.
fn picture<V: Render>(
    look: ThemeMode,
    room: (f32, f32),
    path: &Path,
    build: impl FnOnce() -> V + 'static,
) {
    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(saseon::platform::AppleTextSystem::new()),
        Arc::new(Assets),
        saseon::platform::current_headless_renderer,
    );
    cx.update(|cx| {
        saseon::init(cx);
        cx.set_global(Theme::new(scheme(), look));
        // The new ring then stands whole instead of at some point of its sweep.
        cx.set_reduce_motion(true);
    });
    let (width, height) = room;
    let window = cx
        .open_window(size(px(width), px(height)), |_, cx| cx.new(|_| build()))
        .expect("the headless platform opens a window");
    cx.run_until_parked();
    cx.update_window(window.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .expect("the window is open");
    cx.capture_screenshot(window.into())
        .expect("the headless renderer captures the window")
        .save(path)
        .expect("the shots folder takes a PNG");
}

#[test]
#[ignore = "draws the macOS pictures, for the last comparison and for saseon.xiyo.dev"]
fn macos_pictures() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/shots");
    fs::create_dir_all(&folder).expect("the target folder is ours to write");
    for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
        picture(
            look,
            WINDOW,
            &folder.join(format!("macos-{name}.png")),
            Gallery::new,
        );
    }
}

/// Draws a page of the library whole, a group of parts or the language: in light at a desktop's width and in dark at a
/// phone's, so each is seen in both. A part's own pictures are in both looks.
fn library_pictures(group: Option<Group>) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/shots");
    fs::create_dir_all(&folder).expect("the target folder is ours to write");
    let name = group.map_or("language", Group::name);
    for (look, width, of) in [
        (ThemeMode::Light, WINDOW.0, "light"),
        (ThemeMode::Dark, PHONE.0, "phone"),
    ] {
        picture(
            look,
            // As tall as the longest of them; Metal draws no taller.
            (width, 8000.),
            &folder.join(format!("library-{name}-{of}.png")),
            move || Gallery::opened_at(group),
        );
    }
}

macro_rules! library_pictures {
    ($($name:ident => $group:expr),* $(,)?) => {
        $(
            #[test]
            #[ignore = "draws the gallery's library pages whole, for the last comparison"]
            fn $name() {
                library_pictures($group);
            }
        )*
    };
}

library_pictures!(
    library_pictures_language => None,
    library_pictures_actions => Some(Group::Actions),
    library_pictures_choices => Some(Group::Choices),
    library_pictures_fields => Some(Group::Fields),
    library_pictures_navigation => Some(Group::Navigation),
    library_pictures_overlays => Some(Group::Overlays),
    library_pictures_status => Some(Group::Status),
    library_pictures_data => Some(Group::Data),
    library_pictures_content => Some(Group::Content),
    library_pictures_layout => Some(Group::Layout),
);

/// The window a screen is drawn in, wide enough for its board beside its column, and a phone's.
const SCREEN: (f32, f32) = (1200., 780.);
const PHONE: (f32, f32) = (390., 844.);

/// Draws every screen in both looks, and as a phone has it, into `target/shots`, in the scheme `SASEON_SCHEME` names.
#[test]
#[ignore = "draws whole screens, for the last comparison"]
fn screen_pictures() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/shots");
    fs::create_dir_all(&folder).expect("the target folder is ours to write");
    for screen in Screen::ALL {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let path = folder.join(format!("{}-{name}.png", screen.name()));
            picture(look, SCREEN, &path, move || Alone(screen, None));
        }
        let path = folder.join(format!("{}-phone.png", screen.name()));
        picture(ThemeMode::Dark, PHONE, &path, move || Alone(screen, None));
    }
}

/// A screen alone in its window.
struct Alone(Screen, Option<AnyView>);

impl Render for Alone {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = self.0;
        self.1.get_or_insert_with(|| screen.view(cx)).clone()
    }
}

/// How many tests share the parts' pictures, so they are drawn beside each other.
const SHARES: usize = 6;

/// Draws one share of the parts' examples in both looks into `target/shots/parts`, one picture for each: every part as
/// its page holds it. `SASEON_PART` draws one part alone.
fn part_pictures(share: usize) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/shots/parts");
    fs::create_dir_all(&folder).expect("the target folder is ours to write");
    let only = std::env::var("SASEON_PART").ok();
    let examples = Part::all()
        .filter(|part| only.as_deref().is_none_or(|only| only == part.name()))
        .flat_map(|part| part.examples().iter().map(move |example| (part, *example)));
    for (part, example) in examples.skip(share).step_by(SHARES) {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let path = folder.join(format!("{}_{example}-{name}.png", part.name()));
            picture(look, PART, &path, move || Demo::new(part, example));
        }
    }
}

/// The room a part's example is drawn in: its frame on its page.
const PART: (f32, f32) = (720., 320.);

macro_rules! part_pictures {
    ($($name:ident => $share:literal),* $(,)?) => {
        $(
            #[test]
            #[ignore = "draws every part's examples, for the last comparison"]
            fn $name() {
                part_pictures($share);
            }
        )*
    };
}

part_pictures!(
    parts_pictures_0 => 0,
    parts_pictures_1 => 1,
    parts_pictures_2 => 2,
    parts_pictures_3 => 3,
    parts_pictures_4 => 4,
    parts_pictures_5 => 5,
);

/// The space between the two pictures of a comparison.
const GAP: u32 = 16;

/// The picture before on the left and the one after on the right, on grey; a picture that is new has grey before it.
fn side_by_side(before: Option<&RgbaImage>, after: &RgbaImage) -> RgbaImage {
    let (before_width, before_height) = before.map_or(after.dimensions(), RgbaImage::dimensions);
    let mut joined = RgbaImage::from_pixel(
        before_width + GAP + after.width(),
        before_height.max(after.height()),
        Rgba([128, 128, 128, 255]),
    );
    if let Some(before) = before {
        imageops::replace(&mut joined, before, 0, 0);
    }
    imageops::replace(&mut joined, after, i64::from(before_width + GAP), 0);
    joined
}

#[test]
#[ignore = "puts the base's and this checkout's pictures side by side, only those that changed; cargo xtask compare runs it"]
fn compare_pictures() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/compare");
    let changed = folder.join("changed");
    if changed.exists() {
        fs::remove_dir_all(&changed).expect("the comparison's folder is ours to clear");
    }
    fs::create_dir_all(&changed).expect("the target folder is ours to write");
    let names: Vec<_> = fs::read_dir(folder.join("head"))
        .expect("cargo xtask compare drew this checkout's pictures first")
        .map(|entry| entry.expect("the folder can be read").file_name())
        .collect();
    // A development build takes seconds to read a window's picture and to write one, and there are hundreds.
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..thread::available_parallelism().map_or(1, NonZero::get) {
            scope.spawn(|| {
                while let Some(name) = names.get(next.fetch_add(1, Ordering::Relaxed)) {
                    compare_picture(&folder, name);
                }
            });
        }
    });
}

/// Puts the picture `name` of the base beside this checkout's in `folder`'s `changed`, unless they are the same.
fn compare_picture(folder: &Path, name: &OsStr) {
    let [before, after] = ["base", "head"].map(|side| folder.join(side).join(name));
    // The same pixels are written as the same bytes, which are read at once.
    if fs::read(&before).ok() == fs::read(&after).ok() {
        return;
    }
    let after = image::open(after).expect("the picture is a PNG").to_rgba8();
    let before = image::open(before).ok().map(|picture| picture.to_rgba8());
    if before.as_ref() == Some(&after) {
        return;
    }
    side_by_side(before.as_ref(), &after)
        .save(folder.join("changed").join(name))
        .expect("the comparison's folder takes a PNG");
}

#[test]
fn a_comparison_puts_before_left_and_after_right() {
    let before = RgbaImage::from_pixel(2, 3, Rgba([0, 0, 0, 255]));
    let after = RgbaImage::from_pixel(4, 2, Rgba([255, 255, 255, 255]));
    let joined = side_by_side(Some(&before), &after);
    assert_eq!(joined.dimensions(), (2 + GAP + 4, 3));
    assert_eq!(joined.get_pixel(1, 2), &Rgba([0, 0, 0, 255]));
    assert_eq!(joined.get_pixel(2 + GAP, 0), &Rgba([255, 255, 255, 255]));
    assert_eq!(joined.get_pixel(2 + GAP, 2), &Rgba([128, 128, 128, 255]));
    let new = side_by_side(None, &after);
    assert_eq!(new.get_pixel(0, 0), &Rgba([128, 128, 128, 255]));
}
