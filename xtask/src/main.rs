//! saseon's developer commands: the words every repository of ours has, from `jeopseon-tasks`, and saseon's own. They
//! are the same on macOS, Linux and Windows; `cargo xtask` lists them. Outside tools (git, gh, wasm-bindgen, xcrun,
//! codesign, Xvfb, cwebp, vp) are run as they are.
//!
//! Everything is built with `--workspace`, and what is wanted of it picked by target or by test. With one crate selected
//! cargo unites fewer features and builds GPUI and all its dependants again. The procedural macros, for example,
//! affect the features of `indexmap`, which GPUI depends on. GPUI's build scripts use a few small crates
//! (`rustix`, `libc`, `rand`) with different features. Cargo keeps those builds separate.

#![forbid(unsafe_code)]
#![expect(
    clippy::print_stdout,
    reason = "a command line tool says what it found on standard output"
)]

mod compare;
mod compat;
mod components;
mod ios;
mod lettering;
mod shots;
#[cfg(windows)]
mod windows;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use jeopseon_tasks::{Outcome, Tasks};

/// What the builds may take together: over it goes what was not used for longest. The commands of a day need 4 GB.
const LIMIT: u64 = 12 << 30;

fn main() -> ExitCode {
    Tasks::new("saseon's developer commands.")
        .limit(LIMIT)
        .task(
            "check-minimal",
            "",
            "Checks the library without optional parts or the test harness.",
            |tasks, args| {
                if !args.is_empty() {
                    return Err("usage: cargo xtask check-minimal".into());
                }
                tasks.cargo(&[
                    "clippy", "--locked", "-p", "saseon", "--lib", "--no-default-features",
                    "--", "-D", "warnings",
                ])?;
                Ok(())
            },
        )
        .task(
            "check-driver",
            "",
            "Checks the optional desktop driver without launching an application.",
            |tasks, args| {
                if !args.is_empty() {
                    return Err("usage: cargo xtask check-driver".into());
                }
                tasks.cargo(&[
                    "clippy", "--locked", "-p", "saseon", "-p", "saseon-kit", "-p", "saseon-os",
                    "--lib", "--tests", "--features", "saseon/driver", "--", "-D", "warnings",
                ])?;
                Ok(())
            },
        )
        .task(
            "dev",
            "[--trace]",
            "Builds the gallery and opens it. --trace opens the log of its input and paint beside it.",
            dev,
        )
        .task(
            "compare",
            "[<ref>] [--attach]",
            "Draws the gallery on the base (main) and here, and puts the pictures that changed side by side. --attach adds \
             them to the pull request.",
            compare::command,
        )
        .task(
            "shots",
            "<macos|ios|linux|windows>",
            "The gallery's pictures in both looks, into target/shots.",
            shots::command,
        )
        .task(
            "webp",
            "",
            "Puts the pictures in target/shots on the site, as WebP.",
            shots::webp,
        )
        .task(
            "web",
            "[--out <folder>]",
            "The gallery for the browser, into target/web. A release build.",
            web,
        )
        .task(
            "ios",
            "[install|shots]",
            "The gallery for the iOS simulator, into target/ios/saseon.app.",
            ios::command,
        )
        .task(
            "site",
            "[--deploy]",
            "Builds the homepage with the gallery and Burrow's draft beside it, and checks it. --deploy sends it.",
            site,
        )
        .task(
            "lettering",
            "",
            "Makes saseon's own font, Saseon Stencil, from its drawing (xtask/src/lettering), for the crate and the web.",
            lettering::command,
        )
        .task(
            "components",
            "[<page>] [light|dark|system]",
            "Compares the two libraries in separate windows. Pass --list for the pages.",
            components::command,
        )
        .task(
            "buttons",
            "[light|dark|system]",
            "Opens the Button page in both windows.",
            components::buttons,
        )
        .task(
            "check-components",
            "",
            "Checks both comparison apps without opening windows.",
            components::check,
        )
        .task(
            "compat",
            "",
            "Compiles GPUI Kit 1.2's stories against saseon (kit/compat). It fails on an error about what \
             kit/compat/meant.txt does not name.",
            compat::command,
        )
        .task(
            "publish",
            "[--dry-run]",
            "Publishes the six Saseon release packages. A dry run also packs the pinned GPUI macros locally.",
            publish,
        )
        .task(
            "publish-gpui-macros",
            "[--dry-run]",
            "Publishes only the independently versioned GPUI macro snapshot. Run before the first Saseon release that needs it.",
            publish_gpui_macros,
        )
        .verified_by(
            "saseon as an app has it that leaves every feature out",
            without_features,
        )
        .verified_by(
            "the homepage: its build, tests, types, formatting and lint",
            page,
        )
        .main()
}

/// How a task of saseon's own is used, for one that was given other words.
fn usage<T>(task: &str) -> Result<T, Box<dyn std::error::Error>> {
    Err(format!("usage: cargo xtask {task}").into())
}

/// Where cargo builds: `CARGO_TARGET_DIR`, or the repository's `target`.
fn target() -> PathBuf {
    env::var_os("CARGO_TARGET_DIR").map_or_else(|| "target".into(), PathBuf::from)
}

/// Runs `command`, whose words are not all text: a path among them.
fn run(command: &mut Command) -> Outcome {
    let status = command
        .status()
        .map_err(|error| format!("{command:?}: {error}"))?;
    if !status.success() {
        return Err(format!("{command:?} failed: {status}").into());
    }
    Ok(())
}

/// What `command` printed, which must succeed.
fn read(command: &mut Command) -> Result<String, Box<dyn std::error::Error>> {
    let output = command
        .output()
        .map_err(|error| format!("{command:?}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{command:?} failed: {}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The gallery's program, built as the tests build what it stands on.
fn gallery(tasks: &Tasks, more: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    tasks.build(&[&["--workspace", "--bin", "saseon-gallery"][..], more].concat())?;
    let program = target()
        .join("debug")
        .join(format!("saseon-gallery{}", env::consts::EXE_SUFFIX));
    Ok(program.display().to_string())
}

fn dev(tasks: &Tasks, words: &[&str]) -> Outcome {
    let program = match words {
        [] => gallery(tasks, &[])?,
        ["--trace"] => gallery(tasks, &["--features", "saseon-gallery/trace"])?,
        _ => return usage("dev [--trace]"),
    };
    tasks.program(&program, &[])?;
    Ok(())
}

/// Builds the gallery for the browser: the wasm module, its JavaScript and the page that runs it. Needs the
/// wasm32-unknown-unknown target and wasm-bindgen-cli of the version in Cargo.lock. The module is built for size, one
/// unit linked whole, with no debug info and no name section, so it stays under the 25 MiB a host such as Cloudflare
/// takes for one file.
fn web(tasks: &Tasks, words: &[&str]) -> Outcome {
    let out = match words {
        [] => Path::new("target/web"),
        ["--out", out] => Path::new(out),
        _ => return usage("web [--out <folder>]"),
    };
    tasks.cargo(&[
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
    ])?;
    if out.exists() {
        fs::remove_dir_all(out).map_err(|error| format!("{}: {error}", out.display()))?;
    }
    let module = target().join("wasm32-unknown-unknown/release/saseon_gallery.wasm");
    run(Command::new("wasm-bindgen")
        .args([
            "--target",
            "web",
            "--no-typescript",
            "--remove-name-section",
            "--out-dir",
        ])
        .arg(out)
        .arg(module))?;
    copy(
        Path::new("site/src/lib/assets/favicon.svg"),
        &out.join("favicon.svg"),
    )?;
    copy(Path::new("gallery/web/index.html"), &out.join("index.html"))
}

fn site(tasks: &Tasks, words: &[&str]) -> Outcome {
    let deploy = match words {
        [] => false,
        ["--deploy"] => true,
        _ => return usage("site [--deploy]"),
    };
    homepage(tasks)?;
    if deploy {
        tasks.program("vp", &["-C", "site", "dlx", "wrangler@4", "deploy"])?;
    }
    Ok(())
}

/// Builds the homepage and checks it. Its tests read the built site, so the build comes first.
fn homepage(tasks: &Tasks) -> Outcome {
    let steps: [&[&str]; 5] = [
        &["install", "--frozen-lockfile"],
        &["build"],
        &["test"],
        &["run", "types"],
        &["check"],
    ];
    for step in steps {
        tasks.program("vp", &[&["-C", "site"], step].concat())?;
    }
    Ok(())
}

/// The same for the page alone: the gallery's web build is a release build, and the draft is in Burrow's checkout
/// (`site/vite.config.ts`).
fn page(tasks: &Tasks) -> Outcome {
    tasks.with_env("SASEON_SITE_ONLY", "1", homepage)
}

/// saseon with none of its default features, which nothing else here compiles. The test support and the macros are named so
/// that GPUI has the features it has for the other tasks, and is not compiled for this one.
fn without_features(tasks: &Tasks) -> Outcome {
    tasks.cargo(&[
        "clippy",
        "--locked",
        "-p",
        "saseon",
        "-p",
        "saseon-component-macros",
        "-p",
        GPUI_MACROS,
        "--lib",
        "--no-default-features",
        "--features",
        "saseon/test-support",
        "--",
        "-D",
        "warnings",
    ])?;
    Ok(())
}

/// A change in the GPUI macro expansion has its own release, pinned exactly by saseon.
const GPUI_MACROS: &str = "saseon-gpui-macros";

/// Packages sharing the workspace version, in publication order.
const SASEON_RELEASE: [&str; 6] = [
    "saseon-component-macros",
    "saseon-os",
    "saseon-kit",
    "saseon-assets",
    "saseon-core",
    "saseon",
];

/// Every package that may be published, including the separately released prerequisite.
fn all_packages() -> impl Iterator<Item = &'static str> {
    std::iter::once(GPUI_MACROS).chain(SASEON_RELEASE)
}

fn publish_gpui_macros(tasks: &Tasks, words: &[&str]) -> Outcome {
    match words {
        [] => tasks.program("cargo", &["publish", "--locked", "-p", GPUI_MACROS])?,
        ["--dry-run"] => tasks.program(
            "cargo",
            &["publish", "--locked", "--dry-run", "-p", GPUI_MACROS],
        )?,
        _ => return usage("publish-gpui-macros [--dry-run]"),
    }
    Ok(())
}

/// Give Cargo the whole release in one invocation. It resolves the pinned macro
/// dependency and verifies all packages before the first upload. Dry runs include
/// the local snapshot so both groups can be checked before either is published.
fn publish(tasks: &Tasks, words: &[&str]) -> Outcome {
    let mut args = vec!["publish", "--locked"];
    match words {
        [] => {}
        ["--dry-run"] => args.extend(["--dry-run", "-p", GPUI_MACROS]),
        _ => return usage("publish [--dry-run]"),
    }
    args.extend(SASEON_RELEASE.into_iter().flat_map(|name| ["-p", name]));
    tasks.program("cargo", &args)?;
    Ok(())
}

/// Copies `from` to `to`.
fn copy(from: &Path, to: &Path) -> Outcome {
    fs::copy(from, to)
        .map_err(|error| format!("{} to {}: {error}", from.display(), to.display()))?;
    Ok(())
}

/// Makes `folder` and those above it.
fn folder(folder: &Path) -> Outcome {
    fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::process::Command;

    use super::{GPUI_MACROS, SASEON_RELEASE, all_packages, read};

    #[test]
    fn publish_each_library_once_after_its_dependencies() {
        let metadata = read(Command::new(env!("CARGO")).args([
            "metadata",
            "--format-version=1",
            "--locked",
            "--offline",
            "--no-deps",
        ]))
        .expect("the workspace manifests resolve without the registry");
        let workspace: serde_json::Value =
            serde_json::from_str(&metadata).expect("Cargo metadata is JSON");
        let packages = workspace["packages"]
            .as_array()
            .expect("workspace packages");
        let mut pending: BTreeSet<_> = packages
            .iter()
            .filter(|package| package["publish"].is_null())
            .map(|package| package["name"].as_str().expect("package name"))
            .collect();
        let find = |name: &str| {
            packages
                .iter()
                .find(|p| p["name"] == name)
                .expect("listed package")
        };
        let ui = find("saseon");
        let snapshot = find(GPUI_MACROS);
        assert!(!SASEON_RELEASE.contains(&GPUI_MACROS));
        let pin = ui["dependencies"]
            .as_array()
            .expect("dependencies")
            .iter()
            .find(|dep| dep["name"] == GPUI_MACROS)
            .expect("direct GPUI macro dependency");
        let version = snapshot["version"].as_str().expect("GPUI macro version");
        assert_eq!(pin["req"], format!("={version}"));
        let mut published = BTreeSet::new();
        for name in all_packages() {
            assert!(
                pending.remove(name),
                "{name} is missing, private or repeated"
            );
            let package = find(name);
            if name != GPUI_MACROS {
                assert_eq!(
                    package["version"], ui["version"],
                    "release version of {name}"
                );
            }
            for dependency in package["dependencies"].as_array().expect("dependencies") {
                if dependency["kind"] != "dev" && dependency["path"].is_string() {
                    let required = dependency["name"].as_str().expect("dependency name");
                    assert!(
                        published.contains(required),
                        "publish {required} before {name}"
                    );
                }
            }
            published.insert(name);
        }
        assert!(pending.is_empty(), "missing publications: {pending:?}");
    }
}
