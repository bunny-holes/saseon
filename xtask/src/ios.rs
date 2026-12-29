//! The gallery for the iOS simulator, in target/ios/saseon.app. With `install` it goes on the booted simulator; with
//! `shots` a picture is taken in each look into target/shots too, and the simulator gets its look back.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

use jeopseon_tasks::{Outcome, Tasks};

use crate::{copy, folder, read, target, usage};

/// The simulator's Rust target.
const TARGET: &str = "aarch64-apple-ios-sim";

/// The gallery's bundle id, as `gallery/ios/Info.plist` has it.
const ID: &str = "dev.xiyo.saseon.gallery";

pub(crate) fn command(tasks: &Tasks, words: &[&str]) -> Outcome {
    let (install, shots) = match words {
        [] => (false, false),
        ["install"] => (true, false),
        ["shots"] => (true, true),
        _ => return usage("ios [install|shots]"),
    };
    tasks.with_env("IPHONEOS_DEPLOYMENT_TARGET", "15.0", |tasks| {
        tasks.cargo(&[
            "build",
            "--locked",
            "-p",
            "saseon-gallery",
            "--bin",
            "saseon-gallery",
            "--target",
            TARGET,
        ])
    })?;
    let app = Path::new("target/ios/saseon.app");
    if app.exists() {
        fs::remove_dir_all(app).map_err(|error| format!("{}: {error}", app.display()))?;
    }
    folder(app)?;
    copy(
        &target().join(TARGET).join("debug/saseon-gallery"),
        &app.join("saseon-gallery"),
    )?;
    copy(Path::new("gallery/ios/Info.plist"), &app.join("Info.plist"))?;
    let bundle = "target/ios/saseon.app";
    tasks.program("codesign", &["--force", "--sign", "-", bundle])?;
    if install {
        tasks.program("xcrun", &["simctl", "install", "booted", bundle])?;
    }
    if shots {
        pictures(tasks)?;
    }
    Ok(())
}

fn pictures(tasks: &Tasks) -> Outcome {
    // `xcrun simctl …` on the booted simulator.
    let simctl = |words: &[&str]| tasks.program("xcrun", &[&["simctl"], words].concat());
    let told = |words: &[&str]| read(Command::new("xcrun").arg("simctl").args(words));
    let was = told(&["ui", "booted", "appearance"])?;
    simctl(&[
        "status_bar",
        "booted",
        "override",
        "--time",
        "9:41",
        "--dataNetwork",
        "wifi",
        "--wifiBars",
        "3",
        "--cellularMode",
        "active",
        "--cellularBars",
        "4",
        "--batteryState",
        "charged",
        "--batteryLevel",
        "100",
    ])?;
    // Launched once first, so the pictures have no "back to the app before" link in the status bar.
    told(&["launch", "booted", ID])?;
    sleep(Duration::from_secs(3));
    folder(Path::new("target/shots"))?;
    for look in ["light", "dark"] {
        simctl(&["terminate", "booted", ID])?;
        simctl(&["ui", "booted", "appearance", look])?;
        told(&["launch", "booted", ID])?;
        sleep(Duration::from_secs(4));
        let shot = format!("target/shots/ios-{look}.png");
        told(&["io", "booted", "screenshot", "--type=png", &shot])?;
    }
    simctl(&["terminate", "booted", ID])?;
    simctl(&["ui", "booted", "appearance", &was])?;
    simctl(&["status_bar", "booted", "clear"])?;
    Ok(())
}
