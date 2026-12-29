//! saseon's own work, the same command on macOS, Linux and Windows. Outside tools (git, gh, wasm-bindgen, xcrun,
//! codesign, Xvfb, cwebp, vp) are run as they are, each named once below.
//!
//! ```text
//! cargo xtask check                 the one check: a change is done when it passes
//! cargo xtask compare [ref] [--attach]
//!                                   the last comparison: the gallery drawn on the base and on this checkout
//! cargo xtask web [--out <folder>]  the gallery for the browser (the site's `vp build` runs it)
//! cargo xtask ios [install|shots]   the gallery for the iOS simulator
//! cargo xtask shots <macos|ios|linux|windows>
//!                                   the gallery's pictures in both looks, into target/shots
//! cargo xtask webp                  the pictures in target/shots onto the site, as WebP
//! cargo xtask publish [--dry-run]   every published crate onto crates.io, in the order they depend on each other
//! cargo xtask components [page] [light|dark|system]  GPUI Kit and saseon in two desktop windows
//! cargo xtask compat                GPUI Kit 1.0's stories built against saseon with `gpui_kit` renamed (kit/compat)
//! ```

#![forbid(unsafe_code)]
#![expect(
    clippy::print_stdout,
    reason = "a command line tool says what it found on standard output"
)]

mod compare;
mod components;
mod ios;
mod shots;
#[cfg(windows)]
mod windows;

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// What went wrong, said to the person who ran the command.
type Outcome = Result<(), String>;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let outcome = match args.as_slice() {
        ["check"] => check(),
        ["compare", rest @ ..] => compare::command(rest),
        ["web"] => web(&root().join("target/web")),
        ["web", "--out", out] => web(&root().join(out)),
        ["ios", rest @ ..] => ios::command(rest),
        ["shots", "macos"] => shots::macos(),
        ["shots", "ios"] => ios::command(&["shots"]),
        ["shots", "linux"] => shots::linux(),
        ["shots", "windows"] => shots::windows(),
        ["webp"] => shots::webp(),
        ["publish"] => publish(false),
        ["publish", "--dry-run"] => publish(true),
        ["components", "--list"] => components::list(),
        ["components" | "buttons"] => components::launch("button", None),
        [
            "components" | "buttons",
            mode @ ("light" | "dark" | "system"),
        ] => components::launch("button", Some(mode)),
        ["components", page] => components::launch(page, None),
        ["components", page, mode @ ("light" | "dark" | "system")] => {
            components::launch(page, Some(mode))
        }
        ["compat"] => compat(),
        _ => Err(USAGE.to_owned()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// The commands, as `cargo xtask` with nothing after it says them.
const USAGE: &str = "cargo xtask <command>
  check                         rustfmt, clippy, the tests, cargo-deny, then the site's install, build, tests,
                                svelte-check and vp check
  compare [ref] [--attach]      the gallery drawn on the base (main) and here, only the changed pictures side by side
  web [--out <folder>]          the gallery for the browser, into target/web
  ios [install|shots]           the gallery for the iOS simulator, into target/ios/saseon.app
  shots <macos|ios|linux|windows>
                                the gallery's pictures in both looks, into target/shots
  webp                          the pictures in target/shots onto the site, as WebP
  publish [--dry-run]           every published crate onto crates.io, each after those it depends on
  components [page] [light|dark|system]  compare GPUI Kit and saseon side by side
                                components --list shows the available pages
  buttons [light|dark|system]          alias for components
  compat                        GPUI Kit 1.0's stories built against saseon with `gpui_kit` renamed (kit/compat)";

/// The repository: the folder above this crate.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits in the repository")
        .to_path_buf()
}

/// Where cargo builds: `CARGO_TARGET_DIR`, or the repository's `target`.
fn target() -> PathBuf {
    env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from)
}

/// Cargo, the one that runs this.
fn cargo() -> Command {
    let mut command = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command.current_dir(root());
    command
}

/// `program` with `args`, run from the repository.
fn tool<I, S>(program: &str, args: I) -> Command
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut command = Command::new(program);
    command.args(args).current_dir(root());
    command
}

/// Runs `command` and fails when it does.
fn run(command: &mut Command) -> Outcome {
    let status = command
        .status()
        .map_err(|error| format!("{}: {error}", said(command)))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{} failed: {status}", said(command)))
    }
}

/// What `command` printed, which must succeed.
fn read(command: &mut Command) -> Result<String, String> {
    let output = command
        .output()
        .map_err(|error| format!("{}: {error}", said(command)))?;
    if !output.status.success() {
        return Err(format!(
            "{} failed: {}\n{}",
            said(command),
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// `command` as it would be typed.
fn said(command: &Command) -> String {
    let mut words = vec![command.get_program().to_string_lossy().into_owned()];
    words.extend(
        command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned()),
    );
    words.join(" ")
}

/// The one check. A change is done when this passes: the crate, the gallery, xtask and the site.
fn check() -> Outcome {
    run(cargo().args(["fmt", "--all", "--check"]))?;
    run(cargo().args([
        "clippy",
        "--workspace",
        "--all-targets",
        "--locked",
        "--",
        "-D",
        "warnings",
    ]))?;
    run(cargo().args(["nextest", "run", "--workspace", "--locked"]))?;
    // nextest runs no doc tests: the examples in the docs are run here.
    run(cargo().args(["test", "--doc", "--workspace", "--locked"]))?;
    run(cargo().args(["deny", "--locked", "check"]))?;
    // The page alone: the gallery's web build is a release build, and the draft comes from Burrow. The tests read the
    // built site, so the build comes first.
    let site = root().join("site");
    let vp = |args: &[&str]| -> Outcome {
        run(tool("vp", args)
            .current_dir(&site)
            .env("SASEON_SITE_ONLY", "1"))
    };
    vp(&["install", "--frozen-lockfile"])?;
    vp(&["build"])?;
    vp(&["test"])?;
    vp(&["run", "types"])?;
    vp(&["check"])
}

/// The crates saseon publishes, each after those it depends on. They are released together, at one version.
const PUBLISHED: [&str; 9] = [
    "saseon-gpui",
    "saseon-kit-macros",
    "saseon-kit",
    "saseon-os",
    "saseon-theme",
    "saseon-assets",
    "saseon-test",
    "saseon-core",
    "saseon",
];

/// Publishes every crate of [`PUBLISHED`] in its order. A dry run packs and builds them all against each other at once,
/// as none of this version is on crates.io yet; a real one sends each and waits until crates.io has it before the next.
fn publish(dry_run: bool) -> Outcome {
    if dry_run {
        let mut command = cargo();
        command.args(["publish", "--locked", "--dry-run"]);
        for name in PUBLISHED {
            command.args(["-p", name]);
        }
        return run(&mut command);
    }
    for name in PUBLISHED {
        run(cargo().args(["publish", "--locked", "-p", name]))?;
    }
    Ok(())
}

/// Builds GPUI Kit 1.0's own stories against saseon with `gpui_kit` renamed and nothing else (`kit/compat`, a workspace
/// of its own with its target beside the main one): it passes when an app written for Kit moves to saseon by its name
/// alone, colour aside.
fn compat() -> Outcome {
    run(cargo()
        .current_dir(root().join("kit/compat"))
        .env("CARGO_TARGET_DIR", target().join("compat"))
        .args(["check", "--all-targets"]))
}

/// Builds the gallery for the browser into `out`: the wasm module, its JavaScript and the page that runs it. Needs the
/// wasm32-unknown-unknown target and wasm-bindgen-cli of the version in Cargo.lock. The module is built for size, one
/// unit linked whole, with no debug info and no name section, so it stays under the 25 MiB a host such as Cloudflare takes for one file.
fn web(out: &Path) -> Outcome {
    run(cargo().args([
        "rustc",
        "--locked",
        "--config",
        "profile.release.opt-level=\"s\"",
        "--config",
        "profile.release.lto=true",
        "--config",
        "profile.release.codegen-units=1",
        "--config",
        "profile.release.strip=\"debuginfo\"",
        "-p",
        "saseon-gallery",
        "--lib",
        "--target",
        "wasm32-unknown-unknown",
        "--release",
        "--crate-type",
        "cdylib",
    ]))?;
    if out.exists() {
        fs::remove_dir_all(out).map_err(|error| format!("{}: {error}", out.display()))?;
    }
    run(tool(
        "wasm-bindgen",
        [
            "--target",
            "web",
            "--no-typescript",
            "--remove-name-section",
            "--out-dir",
        ],
    )
    .arg(out)
    .arg(target().join("wasm32-unknown-unknown/release/saseon_gallery.wasm")))?;
    copy(
        &root().join("gallery/web/index.html"),
        &out.join("index.html"),
    )
}

/// Copies `from` to `to`.
fn copy(from: &Path, to: &Path) -> Outcome {
    fs::copy(from, to)
        .map(drop)
        .map_err(|error| format!("{} to {}: {error}", from.display(), to.display()))
}

/// Makes `folder` and those above it.
fn folder(folder: &Path) -> Outcome {
    fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))
}
