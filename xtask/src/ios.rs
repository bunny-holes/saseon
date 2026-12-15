//! The gallery for the iOS simulator, in target/ios/saseon.app. With `install` it goes on the booted simulator; with
//! `shots` a picture is taken in each look into target/shots too, and the simulator gets its look back.

use std::thread::sleep;
use std::time::Duration;

use crate::{Outcome, cargo, copy, folder, read, root, target, tool};

/// The simulator's Rust target.
const TARGET: &str = "aarch64-apple-ios-sim";

/// The gallery's bundle id, as `gallery/ios/Info.plist` has it.
const ID: &str = "dev.xiyo.saseon.gallery";

pub(crate) fn command(args: &[&str]) -> Outcome {
    let (install, shots) = match args {
        [] => (false, false),
        ["install"] => (true, false),
        ["shots"] => (true, true),
        _ => return Err("ios takes install or shots, or nothing".to_owned()),
    };
    crate::run(cargo().env("IPHONEOS_DEPLOYMENT_TARGET", "15.0").args([
        "build",
        "--locked",
        "-p",
        "saseon-gallery",
        "--bin",
        "saseon-gallery",
        "--target",
        TARGET,
    ]))?;
    let app = root().join("target/ios/saseon.app");
    if app.exists() {
        std::fs::remove_dir_all(&app).map_err(|error| format!("{}: {error}", app.display()))?;
    }
    folder(&app)?;
    copy(
        &target().join(TARGET).join("debug/saseon-gallery"),
        &app.join("saseon-gallery"),
    )?;
    copy(
        &root().join("gallery/ios/Info.plist"),
        &app.join("Info.plist"),
    )?;
    crate::run(tool("codesign", ["--force", "--sign", "-"]).arg(&app))?;
    if install {
        crate::run(tool("xcrun", ["simctl", "install", "booted"]).arg(&app))?;
    }
    if shots {
        pictures()?;
    }
    Ok(())
}

/// `xcrun simctl …` on the booted simulator.
fn simctl(args: &[&str]) -> Outcome {
    crate::run(tool("xcrun", ["simctl"]).args(args))
}

fn pictures() -> Outcome {
    let was = read(&mut tool("xcrun", ["simctl", "ui", "booted", "appearance"]))?;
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
    read(&mut tool("xcrun", ["simctl", "launch", "booted", ID]))?;
    sleep(Duration::from_secs(3));
    let shots = root().join("target/shots");
    folder(&shots)?;
    for look in ["light", "dark"] {
        simctl(&["terminate", "booted", ID])?;
        simctl(&["ui", "booted", "appearance", look])?;
        read(&mut tool("xcrun", ["simctl", "launch", "booted", ID]))?;
        sleep(Duration::from_secs(4));
        read(
            tool(
                "xcrun",
                ["simctl", "io", "booted", "screenshot", "--type=png"],
            )
            .arg(shots.join(format!("ios-{look}.png"))),
        )?;
    }
    simctl(&["terminate", "booted", ID])?;
    simctl(&["ui", "booted", "appearance", &was])?;
    simctl(&["status_bar", "booted", "clear"])
}
