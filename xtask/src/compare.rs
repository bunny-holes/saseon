//! The last comparison, for a release pull request or when asked; a change of look is otherwise checked with the text
//! snapshots the tests leave. Draws the gallery headless with Metal (the renderer and text system its window uses) on
//! the base, `main` unless a ref is given, and on this checkout: its window in every scheme and look, its library's
//! pages, its whole screens and every part's examples in both looks. It puts side by side, the base on the left, only the
//! pictures that changed, in target/compare/changed. With `--attach` it attaches the windows, the pages and the screens to
//! this branch's pull request; the parts' stay in the folder, some hundreds when a look changes. macOS only: GPUI 0.3.0
//! has no headless renderer on Windows.

use std::fs;
use std::io;
use std::path::{self, Path, PathBuf};
use std::process::Command;

use jeopseon_tasks::{Builds, Outcome, Tasks};

use crate::shots::PLATFORMS;
use crate::{LIMIT, PUBLISHED, copy, folder, read, target, usage};

pub(crate) fn command(tasks: &Tasks, words: &[&str]) -> Outcome {
    let mut base = "main";
    let mut attach = false;
    for &word in words {
        match word {
            "--attach" => attach = true,
            _ if word.starts_with('-') => return usage("compare [<ref>] [--attach]"),
            _ => base = word,
        }
    }
    let compare = Path::new("target/compare");
    let tree = compare.join("tree");
    if tree.exists() {
        tasks.program("git", &["worktree", "remove", "--force", text(&tree)?])?;
    }
    if compare.exists() {
        fs::remove_dir_all(compare).map_err(|error| format!("{}: {error}", compare.display()))?;
    }
    folder(&compare.join("base"))?;
    folder(&compare.join("head"))?;
    let its_own = build_beside_this_checkout(compare)?;
    tasks.program(
        "git",
        &["worktree", "add", "--quiet", "--detach", text(&tree)?, base],
    )?;
    let drawn = Worktree(tree);
    pictures(&drawn.0, &its_own, &compare.join("base"))?;
    pictures(Path::new("."), &[], &compare.join("head"))?;
    drop(drawn);
    tasks.test(&["--", "--ignored", "compare_pictures"])?;

    let mut changed: Vec<PathBuf> = fs::read_dir(compare.join("changed"))
        .map_err(|error| format!("target/compare/changed: {error}"))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
        .collect();
    changed.sort();
    if changed.is_empty() {
        println!("No picture changed from {base}.");
        return Ok(());
    }
    let (parts, windows): (Vec<PathBuf>, Vec<PathBuf>) = changed
        .into_iter()
        .partition(|picture| name(picture).starts_with(PART));
    println!("Changed from {base}, before on the left, in target/compare/changed:");
    for picture in &windows {
        println!("  {}", name(picture));
    }
    println!(
        "  {} pictures of the parts' examples ({PART}*)",
        parts.len()
    );
    if attach && !windows.is_empty() {
        let number =
            read(Command::new("gh").args(["pr", "view", "--json", "number", "--jq", ".number"]))?;
        let mut words = vec!["pr".to_owned(), "edit".to_owned(), number];
        for picture in &windows {
            words.push("--attach".to_owned());
            words.push(format!(
                "{}#{}: {base} on the left, this branch on the right",
                picture.display(),
                name(picture)
            ));
        }
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        tasks.program("gh", &words)?;
    }
    Ok(())
}

/// What the name of a picture of a part's example begins with.
const PART: &str = "part-";

/// The name of `picture`, without its folder and its extension.
fn name(picture: &Path) -> String {
    picture
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn text(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("{} is no text", path.display()))
}

/// The base's checkout, taken away again however the comparison ends.
struct Worktree(PathBuf);

impl Drop for Worktree {
    fn drop(&mut self) {
        let _ = Command::new("git")
            .args(["worktree", "remove", "--force"])
            .arg(&self.0)
            .status();
    }
}

/// Has cargo build the base, which is checked out below `compare`, in the folder of this checkout: GPUI and all the rest
/// that both stand on is there already. It gives the words that keep the two apart. Cargo knows a crate by its name, its
/// version and its place in the workspace, which are the same here and there, so the base's crates get a setting that
/// changes nothing but their names on disk: one codegen unit fewer than the 256 of a development build. What they leave
/// goes when nothing was compared for three days.
fn build_beside_this_checkout(compare: &Path) -> Result<[&'static str; 2], io::Error> {
    let built = path::absolute(target())?;
    fs::create_dir_all(compare.join(".cargo"))?;
    fs::write(
        compare.join(".cargo/config.toml"),
        format!("[build]\ntarget-dir = '{}'\n", built.display()),
    )?;
    let apart: Vec<String> = PUBLISHED
        .iter()
        .chain(&["saseon-gallery", "xtask"])
        .map(|name| format!("[profile.dev.package.{name}]\ncodegen-units = 255\n"))
        .collect();
    fs::write(compare.join("base.toml"), apart.concat())?;
    Ok(["--config", "../base.toml"])
}

/// The gallery's ignored tests that draw all but its window, in both looks. A base from before one of them has none of its
/// pictures, and then they are new.
const REST: [&str; 3] = ["library_pictures", "screen_pictures", "parts_pictures"];

/// Draws the pictures of the checkout at `checkout` into `out`: its window for each scheme and look, and in saseon's all
/// that [`REST`] draws.
fn pictures(checkout: &Path, its_own: &[&str], out: &Path) -> Outcome {
    let run = [&["nextest", "run", "--workspace", "--locked"], its_own].concat();
    let shots = checkout.join("target/shots");
    // What an earlier run drew of a screen or a part that is gone since would look unchanged.
    for (picture, _) in rest(&shots)? {
        fs::remove_file(&picture).map_err(|error| format!("{}: {error}", picture.display()))?;
    }
    // saseon's comes last, so the pictures left in target/shots are the ones the homepage shows.
    for scheme in ["silseon", "gwangseon", "saseon"] {
        let builds = Builds::of(checkout)?
            .limit(LIMIT)
            .env("SASEON_SCHEME", scheme);
        let swept = builds.cargo(&[&*run, &["--", "--ignored", "macos_pictures"]].concat())?;
        eprintln!("{swept}");
        for look in ["light", "dark"] {
            copy(
                &shots.join(format!("macos-{look}.png")),
                &out.join(format!("{scheme}-{look}.png")),
            )?;
        }
    }
    let swept = Builds::of(checkout)?
        .limit(LIMIT)
        .cargo(&[&*run, &["--no-tests=pass", "--", "--ignored"], &REST].concat())?;
    eprintln!("{swept}");
    for (picture, before) in rest(&shots)? {
        copy(
            &picture,
            &out.join(format!("{before}{}.png", name(&picture))),
        )?;
    }
    Ok(())
}

/// The pictures in `shots` that [`REST`] draws, each with what its name in the comparison begins with. The gallery's
/// window on a platform is none of them: a release takes it (`cargo xtask shots`), some of it on other machines.
fn rest(shots: &Path) -> Result<Vec<(PathBuf, &'static str)>, String> {
    let mut drawn = Vec::new();
    for (folder, before) in [(shots.to_owned(), ""), (shots.join("parts"), PART)] {
        if !folder.exists() {
            continue;
        }
        let entries =
            fs::read_dir(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        for entry in entries {
            let picture = entry
                .map_err(|error| format!("{}: {error}", folder.display()))?
                .path();
            let of_a_platform = PLATFORMS
                .iter()
                .any(|platform| name(&picture).starts_with(&format!("{platform}-")));
            if picture.is_file() && (before == PART || !of_a_platform) {
                drawn.push((picture, before));
            }
        }
    }
    Ok(drawn)
}
