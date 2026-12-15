//! The macOS pictures: the gallery drawn headless with Metal and CoreText, the renderer and text system its window uses,
//! in both looks, into `target/shots/`. They are drawn for the last comparison (`cargo xtask compare`, which puts the
//! base's and this checkout's side by side) and, at a release, for saseon.xiyo.dev (`cargo xtask shots macos`).

use std::fs;
use std::path::Path;
use std::sync::Arc;

use gpui::{AppContext as _, HeadlessAppContext, px, size};
use image::{Rgba, RgbaImage, imageops};
use saseon::assets::Assets;
use saseon::theme::{Theme, ThemeMode};

use crate::gallery::Gallery;
use crate::{WINDOW, scheme};

fn picture(look: ThemeMode, path: &Path) {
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
    let (width, height) = WINDOW;
    let window = cx
        .open_window(size(px(width), px(height)), |_, cx| {
            cx.new(|_| Gallery::new())
        })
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
        picture(look, &folder.join(format!("macos-{name}.png")));
    }
}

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
    let mut names: Vec<_> = fs::read_dir(folder.join("head"))
        .expect("cargo xtask compare drew this checkout's pictures first")
        .map(|entry| entry.expect("the folder can be read").file_name())
        .collect();
    names.sort();
    for name in names {
        let after = image::open(folder.join("head").join(&name))
            .expect("the picture is a PNG")
            .to_rgba8();
        let before = image::open(folder.join("base").join(&name))
            .ok()
            .map(|picture| picture.to_rgba8());
        if before.as_ref() == Some(&after) {
            continue;
        }
        side_by_side(before.as_ref(), &after)
            .save(changed.join(&name))
            .expect("the comparison's folder takes a PNG");
    }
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
