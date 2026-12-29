//! A Windows picture of the gallery from the window's own pixels, so nothing else on the screen is in it. The calls to
//! the system are saseon-os's.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use saseon_os::picture;

use jeopseon_tasks::Outcome;

/// Opens `app` in `look`, waits for its window, and writes the inside of the window to `path` as PNG.
pub(crate) fn picture(app: &Path, look: &str, path: &Path) -> Outcome {
    picture::per_monitor_pixels();
    let mut child = Command::new(app)
        .env("SASEON_APPEARANCE", look)
        .spawn()
        .map_err(|error| format!("{}: {error}", app.display()))?;
    let taken = window_of(child.id())
        .ok_or_else(|| "the gallery opened no window in 30 seconds".to_owned())
        .and_then(|window| {
            sleep(Duration::from_secs(3));
            picture::picture(window)
        });
    let _ = child.kill();
    let _ = child.wait();
    let taken = taken?;
    let file = File::create(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), taken.width, taken.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&taken.rgba))
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(())
}

/// The visible window of the process `id`, once it has one, waiting up to 30 seconds.
fn window_of(id: u32) -> Option<isize> {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Some(window) = picture::window_of(id) {
            return Some(window);
        }
        sleep(Duration::from_millis(250));
    }
    None
}
