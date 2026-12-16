//! The last comparison, for a release pull request or when asked; a change of look is otherwise checked with the text
//! snapshots the tests leave. Draws the gallery headless with Metal (the renderer and text system its window uses) on
//! the base, `main` unless a ref is given, and on this checkout, in every scheme and look, and puts side by side, the
//! base on the left, only the pictures that changed, in target/compare/changed. With `--attach` it attaches them to
//! this branch's pull request. macOS only: GPUI 0.3.0 has no headless renderer on Windows.

use std::fs;
use std::path::{Path, PathBuf};

use crate::{Outcome, cargo, copy, folder, read, root, target, tool};

pub(crate) fn command(args: &[&str]) -> Outcome {
    let mut base = "main";
    let mut attach = false;
    for &arg in args {
        match arg {
            "--attach" => attach = true,
            _ if arg.starts_with('-') => {
                return Err(format!("compare takes a ref and --attach, not {arg}"));
            }
            _ => base = arg,
        }
    }
    let compare = root().join("target/compare");
    let tree = compare.join("tree");
    if tree.exists() {
        crate::run(tool("git", ["worktree", "remove", "--force"]).arg(&tree))?;
    }
    if compare.exists() {
        fs::remove_dir_all(&compare).map_err(|error| format!("{}: {error}", compare.display()))?;
    }
    folder(&compare.join("base"))?;
    folder(&compare.join("head"))?;
    crate::run(
        tool("git", ["worktree", "add", "--quiet", "--detach"])
            .arg(&tree)
            .arg(base),
    )?;
    let drawn = Worktree(tree);
    pictures(
        &drawn.0,
        &target().join("compare-base"),
        &compare.join("base"),
    )?;
    pictures(&root(), &target(), &compare.join("head"))?;
    drop(drawn);
    crate::run(cargo().args([
        "test",
        "--quiet",
        "-p",
        "saseon-gallery",
        "--lib",
        "--",
        "--ignored",
        "compare_pictures",
    ]))?;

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
        let number = read(&mut tool(
            "gh",
            ["pr", "view", "--json", "number", "--jq", ".number"],
        ))?;
        let mut edit = tool("gh", ["pr", "edit", number.as_str()]);
        for picture in &changed {
            let name = picture.file_stem().unwrap_or_default().to_string_lossy();
            edit.arg("--attach").arg(format!(
                "{}#{name}: {base} on the left, this branch on the right",
                picture.display()
            ));
        }
        crate::run(&mut edit)?;
    }
    Ok(())
}

/// The base's checkout, taken away again however the comparison ends.
struct Worktree(PathBuf);

impl Drop for Worktree {
    fn drop(&mut self) {
        let _ = tool("git", ["worktree", "remove", "--force"])
            .arg(&self.0)
            .status();
    }
}

/// Draws the pictures of the checkout at `checkout`, built in `built`, into `out`, one for each scheme and look. Each
/// checkout builds in a target folder of its own: their crates have the same names and versions, and in one folder
/// Cargo would take the base's build of a crate for this checkout's. The base's folder, target/compare-base, is kept for
/// the next comparison.
fn pictures(checkout: &Path, built: &Path, out: &Path) -> Outcome {
    for scheme in ["saseon", "silseon", "gwangseon"] {
        crate::run(
            cargo()
                .current_dir(checkout)
                .env("SASEON_SCHEME", scheme)
                .env("CARGO_TARGET_DIR", built)
                .env("SCCACHE_BASEDIRS", checkout)
                .args([
                    "test",
                    "--quiet",
                    "-p",
                    "saseon-gallery",
                    "--lib",
                    "--",
                    "--ignored",
                    "macos_pictures",
                ]),
        )?;
        for look in ["light", "dark"] {
            copy(
                &checkout.join(format!("target/shots/macos-{look}.png")),
                &out.join(format!("{scheme}-{look}.png")),
            )?;
        }
    }
    Ok(())
}
