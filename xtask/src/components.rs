//! One pair per checkout. The launcher owns both children, so replacing a pair
//! never involves looking up processes by name or trusting a saved process id.

use std::env;
use std::fs::{self, File, TryLockError};
use std::io;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::{Outcome, cargo, root, run, target};

const POLL: Duration = Duration::from_millis(100);

macro_rules! catalog {
    ($($category:ident $group:literal { $(($slug:literal, $label:literal, $icon:ident, $module:ident),)+ })+) => {
        const PAGES: &[(&str, &str, &str)] = &[$($(($group, $slug, $label),)+)+];
    };
}
include!("../../kit/side-by-side/catalog.rs");

pub(super) fn list() -> Outcome {
    use std::io::Write as _;
    let mut out = io::stdout().lock();
    for (group, slug, label) in PAGES {
        writeln!(out, "{group:<14} {slug:<22} {label}").map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn page_slug(page: &str) -> Result<&'static str, String> {
    let key = page.replace('_', "-");
    PAGES
        .iter()
        .find(|(_, slug, label)| {
            slug.eq_ignore_ascii_case(&key)
                || label.eq_ignore_ascii_case(&key)
                || (*slug == "button" && key == "layout")
        })
        .map(|(_, slug, _)| *slug)
        .ok_or_else(|| {
            format!(
                "Unknown component {page:?}. Run `cargo xtask components --list` to list the pages."
            )
        })
}

pub(super) fn launch(page: &str, mode: Option<&str>) -> Outcome {
    let page = page_slug(page)?;
    let out = target();
    // Cleaning Cargo artifacts must not detach the launcher from its successor.
    let directory = root().join("kit/side-by-side/.run");
    fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    // Queue builds in invocation order, without disturbing the visible pair on a failed build.
    let build = lock_file(&directory, "build")?;
    build.lock().map_err(|e| e.to_string())?;
    run(cargo()
        .args([
            "build",
            "--locked",
            "--workspace",
            "--manifest-path",
            "kit/side-by-side/Cargo.toml",
            "--target-dir",
        ])
        .arg(&out))?;

    let replace = lock_file(&directory, "replace")?;
    let running = lock_file(&directory, "running")?;
    // Keep the request visible until the previous launcher has reaped both children.
    replace.lock().map_err(|e| e.to_string())?;
    running.lock().map_err(|e| e.to_string())?;
    replace.unlock().map_err(|e| e.to_string())?;

    let mut apps = Vec::new();
    for name in ["gpui-kit", "saseon"] {
        let binary = out
            .join("debug")
            .join(format!("{name}-buttons{}", env::consts::EXE_SUFFIX));
        let child = Command::new(&binary)
            .args(mode)
            .env("SASEON_COMPARISON_PAGE", page)
            .env("SASEON_COMPARISON_PARENT", "1")
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{}: {e}", binary.display()))?;
        apps.push(App { name, child });
    }
    drop(build);
    while !apps.is_empty() {
        match replace.try_lock_shared() {
            Ok(()) => replace.unlock().map_err(|e| e.to_string())?,
            Err(TryLockError::WouldBlock) => break,
            Err(TryLockError::Error(e)) => return Err(e.to_string()),
        }
        for i in (0..apps.len()).rev() {
            let app = &mut apps[i];
            if let Some(status) = app.child.try_wait().map_err(|e| e.to_string())? {
                if !status.success() {
                    return Err(format!("{} failed: {status}", app.name));
                }
                apps.swap_remove(i);
            }
        }
        if !apps.is_empty() {
            thread::sleep(POLL);
        }
    }
    // EOF also closes both windows if this launcher itself is interrupted.
    for app in &mut apps {
        drop(app.child.stdin.take());
    }
    drop(apps);
    drop(running);
    Ok(())
}

fn lock_file(directory: &Path, name: &str) -> Result<File, String> {
    let path = directory.join(name);
    File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))
}

struct App {
    name: &'static str,
    child: Child,
}

impl Drop for App {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) => thread::sleep(Duration::from_millis(25)),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::{PAGES, page_slug, root};
    use std::collections::BTreeSet;

    #[test]
    fn every_gallery_part_has_a_unique_route() {
        let mut slugs = BTreeSet::new();
        for &(_, slug, label) in PAGES {
            assert!(slugs.insert(slug), "duplicate page {slug}");
            assert_eq!(page_slug(slug).as_deref(), Ok(slug));
            assert_eq!(page_slug(label).as_deref(), Ok(slug));
        }
        for part in std::fs::read_dir(root().join("gallery/src/parts"))
            .expect("the gallery is in this checkout")
        {
            let path = part.expect("a readable part").path();
            if path.extension().and_then(|value| value.to_str()) == Some("rs") {
                let name = path.file_stem().expect("part name").to_string_lossy();
                assert!(page_slug(&name).is_ok(), "missing gallery part {name}");
            }
        }
        assert_eq!(page_slug("layout").as_deref(), Ok("button"));
        assert!(page_slug("missing-page").is_err());
    }
}
