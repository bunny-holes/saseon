//! The last comparison, for a release pull request or when asked; a change of look is otherwise checked with the text
//! snapshots the tests leave. Draws the gallery headless with Metal (the renderer and text system its window uses) on
//! the base, `main` unless a ref is given, and on this checkout, in every scheme and look, and puts side by side, the
//! base on the left, only the pictures that changed, in target/compare/changed. With `--attach` it attaches them to
//! this branch's pull request. macOS only: GPUI 0.3.0 has no headless renderer on Windows.

use std::fs;
use std::io;
use std::path::{self, Path, PathBuf};
use std::process::Command;

use jeopseon_tasks::{Builds, Outcome, Tasks};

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
    println!("Changed from {base}, before on the left:");
    for picture in &changed {
        println!("  {}", picture.display());
    }
    if attach {
        let number =
            read(Command::new("gh").args(["pr", "view", "--json", "number", "--jq", ".number"]))?;
        let mut words = vec!["pr".to_owned(), "edit".to_owned(), number];
        for picture in &changed {
            let name = picture.file_stem().unwrap_or_default().to_string_lossy();
            words.push("--attach".to_owned());
            words.push(format!(
                "{}#{name}: {base} on the left, this branch on the right",
                picture.display()
            ));
        }
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        tasks.program("gh", &words)?;
    }
    Ok(())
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

/// Draws the pictures of the checkout at `checkout` into `out`, one for each scheme and look.
fn pictures(checkout: &Path, its_own: &[&str], out: &Path) -> Outcome {
    let run = [&["nextest", "run", "--workspace", "--locked"], its_own].concat();
    for scheme in ["saseon", "silseon", "gwangseon"] {
        let builds = Builds::of(checkout)?
            .limit(LIMIT)
            .env("SASEON_SCHEME", scheme);
        let swept = builds.cargo(&[&*run, &["--", "--ignored", "macos_pictures"]].concat())?;
        eprintln!("{swept}");
        for look in ["light", "dark"] {
            copy(
                &checkout.join(format!("target/shots/macos-{look}.png")),
                &out.join(format!("{scheme}-{look}.png")),
            )?;
        }
    }
    Ok(())
}
