//! What an app written for GPUI Kit 1.0 would miss. Compiles Kit's own stories against saseon with `gpui_kit` renamed
//! and nothing else (`kit/compat`, a workspace of its own that builds in this one's folder). They never compile whole,
//! as some of Kit is another way here on purpose: `kit/compat/meant.txt` names it, and an error about anything else
//! fails the task.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead as _, BufReader};
use std::process::{Command, Stdio};

use jeopseon_tasks::{Builds, Outcome, Tasks};
use serde_json::Value;

use crate::{LIMIT, usage};

/// What saseon has another way than Kit, or not at all.
const MEANT: &str = "kit/compat/meant.txt";

pub(crate) fn command(_: &Tasks, words: &[&str]) -> Outcome {
    if !words.is_empty() {
        return usage("compat");
    }
    let list = fs::read_to_string(MEANT).map_err(|error| format!("{MEANT}: {error}"))?;
    let meant: BTreeSet<&str> = list
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let errors = errors()?;
    let verdict = judge(&errors, &meant);
    for gap in &verdict.gaps {
        eprintln!("{}", gap.text);
    }
    if !verdict.gaps.is_empty() {
        return Err(format!(
            "{} errors are about what {MEANT} does not name: {}",
            verdict.gaps.len(),
            verdict.unnamed.join(", ")
        )
        .into());
    }
    if !verdict.settled.is_empty() {
        return Err(format!(
            "{MEANT} names what no error is about any more: {}",
            verdict.settled.join(", ")
        )
        .into());
    }
    println!(
        "{} errors, all of them about what {MEANT} names.",
        errors.len()
    );
    Ok(())
}

/// One error of the compiler's.
struct Missing {
    /// What it says is not there, as [`names`] gives it.
    names: Vec<String>,
    /// All of it, as the compiler writes it for people.
    text: String,
}

/// What the errors come to beside the list.
struct Verdict<'a> {
    /// The errors about something the list does not name.
    gaps: Vec<&'a Missing>,
    /// What they are about, each once. An error that names nothing is there with its first line.
    unnamed: Vec<&'a str>,
    /// What the list names and no error is about. A gap that came back would hide behind it.
    settled: Vec<&'a str>,
}

fn judge<'a>(errors: &'a [Missing], meant: &BTreeSet<&'a str>) -> Verdict<'a> {
    let mut gaps = Vec::new();
    let mut unnamed = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for error in errors {
        let names = || error.names.iter().map(String::as_str);
        seen.extend(names());
        if error.names.is_empty() {
            unnamed.extend(error.text.lines().next());
        } else if names().all(|name| meant.contains(name)) {
            continue;
        }
        unnamed.extend(names().filter(|name| !meant.contains(name)));
        gaps.push(error);
    }
    Verdict {
        gaps,
        unnamed: unnamed.into_iter().collect(),
        settled: meant.difference(&seen).copied().collect(),
    }
}

/// Compiles the stories and their tests. An error in both is there once.
fn errors() -> Result<Vec<Missing>, Box<dyn std::error::Error>> {
    let builds = Builds::of("kit/compat")?.limit(LIMIT);
    let words = ["check", "--all-targets", "--locked"];
    let mut run = builds.run(&words);
    let mut cargo = with_diagnostics(&builds.command(&words)).spawn()?;
    let mut errors: Vec<Missing> = Vec::new();
    let mut told = BTreeSet::new();
    let mut finished = false;
    for line in cargo
        .stdout
        .take()
        .into_iter()
        .flat_map(|written| BufReader::new(written).split(b'\n'))
    {
        let line = line?;
        run.read(&line);
        let Ok(message) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        finished |= message["reason"] == "build-finished";
        let said = &message["message"];
        if said["level"] != "error" {
            continue;
        }
        let text = said["rendered"].as_str().unwrap_or_default();
        if told.insert(text.to_owned()) {
            errors.push(Missing {
                names: names(
                    said["code"]["code"].as_str().unwrap_or_default(),
                    said["message"].as_str().unwrap_or_default(),
                ),
                text: text.to_owned(),
            });
        }
    }
    let status = cargo.wait()?;
    eprintln!("{}", run.sweep()?);
    if !finished {
        return Err(format!("cargo compiled nothing: {status}").into());
    }
    Ok(errors)
}

/// `command` with the compiler's errors among cargo's messages, where the runner has cargo write them for people.
fn with_diagnostics(command: &Command) -> Command {
    let mut same = Command::new(command.get_program());
    same.args(command.get_args().map(|word| {
        if word == "--message-format=json-render-diagnostics" {
            OsStr::new("--message-format=json")
        } else {
            word
        }
    }));
    if let Some(folder) = command.get_current_dir() {
        same.current_dir(folder);
    }
    for (name, value) in command.get_envs() {
        match value {
            Some(value) => same.env(name, value),
            None => same.env_remove(name),
        };
    }
    same.stdin(Stdio::null()).stdout(Stdio::piped());
    same
}

/// What the error `code` says is not there, as an app would write it: `Theme.border` for a field or a method,
/// `Tag::custom` for a function, `component::white` for what is imported. Nothing for an error that names nothing.
fn names(code: &str, message: &str) -> Vec<String> {
    let quoted: Vec<&str> = message.split('`').skip(1).step_by(2).collect();
    let member = match code {
        "E0609" | "E0615" | "E0616" => ".",
        "E0599" if message.starts_with("no method") => ".",
        "E0599" => "::",
        _ => {
            return quoted
                .iter()
                .map(|path| path.trim_start_matches("saseon::").to_owned())
                .collect();
        }
    };
    let [name, owner, ..] = quoted[..] else {
        return Vec::new();
    };
    let owner = owner.trim_start_matches('&').trim_start_matches("mut ");
    let owner = owner.split('<').next().unwrap_or(owner);
    let owner = owner.rsplit("::").next().unwrap_or(owner);
    vec![format!("{owner}{member}{name}")]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_is_known_by_what_it_says_is_missing() {
        for (code, message, expected) in [
            (
                "E0609",
                "no field `border` on type `&Theme`",
                &["Theme.border"][..],
            ),
            (
                "E0615",
                "attempted to take value of method `radius` on type `&mut saseon_core::Theme`",
                &["Theme.radius"],
            ),
            (
                "E0599",
                "no method named `color` found for struct `gpui::switch::Switch` in the current scope",
                &["Switch.color"],
            ),
            (
                "E0599",
                "no associated function or constant named `custom` found for struct `gpui::tag::Tag<T>` in the \
                 current scope",
                &["Tag::custom"],
            ),
            (
                "E0432",
                "unresolved imports `saseon::component::Colorize`, `saseon::component::white`",
                &["component::Colorize", "component::white"],
            ),
            ("E0624", "method `label` is private", &["label"]),
            ("E0308", "mismatched types", &[]),
        ] {
            assert_eq!(names(code, message), expected, "{message}");
        }
    }

    #[test]
    fn what_is_not_meant_is_a_gap_and_what_is_settled_is_told() {
        let error = |names: &[&str]| Missing {
            names: names.iter().map(ToString::to_string).collect(),
            text: "error: mismatched types\n --> src/lib.rs".to_owned(),
        };
        let errors = [
            error(&["Theme.border"]),
            error(&["component::white", "component::Sheet"]),
            error(&[]),
        ];
        let meant = BTreeSet::from(["Theme.border", "Theme.ring", "component::white"]);
        let verdict = judge(&errors, &meant);
        assert_eq!(verdict.gaps.len(), 2);
        assert_eq!(
            verdict.unnamed,
            ["component::Sheet", "error: mismatched types"]
        );
        assert_eq!(verdict.settled, ["Theme.ring"]);
    }
}
