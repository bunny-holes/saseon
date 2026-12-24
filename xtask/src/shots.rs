//! The gallery's pictures in both looks, into target/shots. They are taken at a release, for the homepage; a change of
//! look is checked with the text snapshots the tests leave, and the last comparison is `cargo xtask compare`. The web
//! picture is target/web (`cargo xtask web`) in Chrome, 960 by 870 at scale 2.

use std::fs;
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use jeopseon_tasks::{Outcome, Tasks};

use crate::{folder, gallery, ios, run, usage};

pub(crate) fn command(tasks: &Tasks, words: &[&str]) -> Outcome {
    match words {
        ["macos"] => macos(tasks),
        ["ios"] => ios::command(tasks, &["shots"]),
        ["linux"] => linux(tasks),
        ["windows"] => windows(tasks),
        _ => usage("shots <macos|ios|linux|windows>"),
    }
}

/// macOS: drawn headless with Metal and CoreText, as the window draws them, by the gallery's own ignored test.
fn macos(tasks: &Tasks) -> Outcome {
    tasks.test(&["--", "--ignored", "macos_pictures"])?;
    Ok(())
}

/// Linux, on a machine without a screen: X11 in Xvfb, drawn by wgpu on Vulkan (lavapipe when there is no GPU), at
/// scale 2 as the other pictures. Needs Xvfb, xwd and `ImageMagick`.
fn linux(tasks: &Tasks) -> Outcome {
    let program = gallery(tasks, &[])?;
    let shots = Path::new("target/shots");
    folder(shots)?;
    for look in ["light", "dark"] {
        // Xvfb picks a free display and says its number.
        let mut screen = Running(
            Command::new("Xvfb")
                .args(["-displayfd", "1", "-screen", "0", "2400x2000x24"])
                .stdout(Stdio::piped())
                .spawn()
                .map_err(|error| format!("Xvfb: {error}"))?,
        );
        let mut number = String::new();
        BufReader::new(screen.0.stdout.take().expect("piped"))
            .read_line(&mut number)
            .map_err(|error| format!("Xvfb: {error}"))?;
        let display = format!(":{}", number.trim());
        let app = Running(
            Command::new(&program)
                .env_remove("WAYLAND_DISPLAY")
                .env("DISPLAY", &display)
                .env("GPUI_X11_SCALE_FACTOR", "2")
                .env("SASEON_APPEARANCE", look)
                .spawn()
                .map_err(|error| format!("saseon-gallery: {error}"))?,
        );
        sleep(Duration::from_secs(10));
        let dump = shots.join(format!("linux-{look}.xwd"));
        run(Command::new("xwd")
            .args(["-display", &display, "-name", "saseon", "-silent", "-out"])
            .arg(&dump))?;
        drop(app);
        drop(screen);
        run(Command::new("convert")
            .arg(format!("xwd:{}", dump.display()))
            .arg(format!(
                "png:{}",
                shots.join(format!("linux-{look}.png")).display()
            )))?;
        fs::remove_file(&dump).map_err(|error| format!("{}: {error}", dump.display()))?;
    }
    Ok(())
}

/// A program stopped when it is dropped.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Windows: from the window's own pixels, so nothing else on the screen is in them. Run it in the signed-in person's
/// session: over ssh, through Task Scheduler with /IT.
#[cfg(windows)]
fn windows(tasks: &Tasks) -> Outcome {
    let program = gallery(tasks, &[])?;
    let shots = Path::new("target/shots");
    folder(shots)?;
    for look in ["light", "dark"] {
        let picture = shots.join(format!("windows-{look}.png"));
        crate::windows::picture(Path::new(&program), look, &picture)?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn windows(_: &Tasks) -> Outcome {
    Err("the Windows pictures are taken on Windows".into())
}

/// Puts the pictures in target/shots on the site as WebP, for the homepage. Needs cwebp.
pub(crate) fn webp(_: &Tasks, words: &[&str]) -> Outcome {
    if !words.is_empty() {
        return usage("webp");
    }
    let out = Path::new("site/static/shots");
    folder(out)?;
    let shots = Path::new("target/shots");
    let mut pictures: Vec<_> = fs::read_dir(shots)
        .map_err(|error| format!("{}: {error}", shots.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
        .collect();
    pictures.sort();
    for picture in pictures {
        let name = picture
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        run(Command::new("cwebp")
            .args(["-quiet", "-q", "90", "-m", "6"])
            .arg(&picture)
            .arg("-o")
            .arg(out.join(format!("{name}.webp"))))?;
    }
    Ok(())
}
