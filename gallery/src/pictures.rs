//! The macOS pictures for saseon.xiyo.dev: the gallery drawn headless with Metal and CoreText, the renderer and text
//! system its window uses, in both looks, into `target/shots/` (`scripts/shots.sh` puts them on the site).

use std::fs;
use std::path::Path;
use std::sync::Arc;

use gpui::{AppContext as _, HeadlessAppContext, WindowAppearance, px, size};
use saseon::assets::{self, Assets};

use crate::gallery::Gallery;
use crate::{WINDOW, theme_for};

fn picture(appearance: WindowAppearance, path: &Path) {
    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(gpui_platform_apple::AppleTextSystem::new()),
        Arc::new(Assets),
        gpui_platform::current_headless_renderer,
    );
    cx.update(|cx| {
        assets::load_fonts(cx);
        cx.set_global(theme_for(appearance));
        // The new ring then stands whole instead of at some point of its sweep.
        cx.set_reduce_motion(true);
    });
    let (width, height) = WINDOW;
    let window = cx
        .open_window(size(px(width), px(height)), |_, cx| cx.new(|_| Gallery))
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
#[ignore = "draws the macOS pictures for saseon.xiyo.dev"]
fn macos_pictures() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/shots");
    fs::create_dir_all(&folder).expect("the target folder is ours to write");
    for (appearance, name) in [
        (WindowAppearance::Light, "light"),
        (WindowAppearance::Dark, "dark"),
    ] {
        picture(appearance, &folder.join(format!("macos-{name}.png")));
    }
}
