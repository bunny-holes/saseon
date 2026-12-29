//! A scheme as a [GPUI Kit](https://github.com/longbridge/gpui-kit) theme: the JSON of Kit's `ThemeSet`
//! (`gpui-component`'s `theme/schema.rs`), a theme for light and one for dark, each colour Kit names given the saseon
//! token that does the same work. An app drawn with Kit's own parts loads it as any Kit theme (Kit's `ThemeRegistry`
//! reads a folder of them) and draws in saseon's colours.
//!
//! ```
//! use saseon::theme::{Scheme, kit};
//!
//! let json = kit::theme_set("saseon", &[&Scheme::SASEON]);
//! assert!(json.contains("\"name\": \"saseon light\""));
//! ```

use std::fmt::Write as _;

use crate::theme::color::Oklch;
use crate::theme::scheme::{Role, Scheme, Shade};
use crate::theme::step::{MONO, SANS};
use crate::theme::token::{ThemeMode, Token};

/// Where Kit keeps the schema its theme files follow.
const SCHEMA: &str =
    "https://github.com/longbridge/gpui-kit/raw/refs/heads/main/.theme-schema.json";

/// A colour of a Kit theme: a token, a role's shade in each look, or a colour with an alpha.
#[derive(Clone, Copy)]
enum Source {
    Token(Token),
    Shade(Role, Shade, Shade),
    On(Role, Shade, Shade),
    Black(u8),
}

/// Each colour Kit names, with the saseon colour that does its work. Hover and press take the next shade toward the
/// ink, as saseon's own parts step a fill.
const COLORS: &[(&str, Source)] = {
    use Role::{Error, Primary, Success, Surface, Warning};
    use Shade::{S200, S300, S400, S500, S600, S700, S800, S900, S950};
    use Source::{Black, On, Shade as At, Token as T};
    use Token::{
        Accent, Faint, Hair, Ink, Muted, OnAccent, OnError, OnPlate, OnSuccess, OnWarning, Panel,
        Panel2, Plate, Ring, Selection, Signal,
    };
    &[
        ("background", T(Panel)),
        ("foreground", T(Ink)),
        ("border", T(Hair)),
        ("input.border", T(Hair)),
        ("ring", T(Ring)),
        ("caret", T(Ink)),
        ("selection.background", T(Selection)),
        ("overlay", Black(0x99)),
        ("window.border", T(Hair)),
        ("muted.background", T(Panel2)),
        ("muted.foreground", T(Muted)),
        ("accent.background", T(Panel2)),
        ("accent.foreground", T(Ink)),
        ("primary.background", T(Accent)),
        ("primary.foreground", T(OnAccent)),
        ("primary.hover.background", At(Primary, S600, S300)),
        ("primary.active.background", At(Primary, S700, S200)),
        ("secondary.background", T(Panel2)),
        ("secondary.foreground", T(Ink)),
        ("secondary.hover.background", At(Surface, S200, S700)),
        ("secondary.active.background", At(Surface, S300, S600)),
        ("danger.background", T(Token::Error)),
        ("danger.foreground", T(OnError)),
        ("danger.hover.background", At(Error, S800, S300)),
        ("danger.active.background", At(Error, S900, S200)),
        ("success.background", T(Token::Success)),
        ("success.foreground", T(OnSuccess)),
        ("success.hover.background", At(Success, S900, S300)),
        ("success.active.background", At(Success, S950, S200)),
        ("warning.background", T(Token::Warning)),
        ("warning.foreground", T(OnWarning)),
        ("warning.hover.background", At(Warning, S900, S300)),
        ("warning.active.background", At(Warning, S950, S200)),
        ("info.background", T(Signal)),
        ("info.foreground", On(Primary, S700, S400)),
        ("info.hover.background", At(Primary, S800, S300)),
        ("info.active.background", At(Primary, S900, S200)),
        ("link", T(Signal)),
        ("link.hover", At(Primary, S800, S300)),
        ("link.active", At(Primary, S900, S200)),
        ("popover.background", T(Panel)),
        ("popover.foreground", T(Ink)),
        ("accordion.background", T(Panel)),
        ("group_box.background", T(Panel2)),
        ("group_box.foreground", T(Ink)),
        ("group_box.title.foreground", T(Muted)),
        ("description_list.label.background", T(Panel2)),
        ("description_list.label.foreground", T(Muted)),
        ("list.background", T(Panel)),
        ("list.even.background", T(Panel)),
        ("list.head.background", T(Panel2)),
        ("list.hover.background", T(Panel2)),
        ("list.active.background", T(Selection)),
        ("list.active.border", T(Ring)),
        ("list.highlight.foreground", T(Signal)),
        ("table.background", T(Panel)),
        ("table.even.background", T(Panel)),
        ("table.head.background", T(Panel2)),
        ("table.head.foreground", T(Muted)),
        ("table.foot.background", T(Panel2)),
        ("table.foot.foreground", T(Muted)),
        ("table.hover.background", T(Panel2)),
        ("table.active.background", T(Selection)),
        ("table.active.border", T(Ring)),
        ("table.row.border", T(Faint)),
        ("tab_bar.background", T(Panel2)),
        ("tab_bar.segmented.background", T(Panel2)),
        ("tab.background", T(Panel2)),
        ("tab.foreground", T(Muted)),
        ("tab.active.background", T(Panel)),
        ("tab.active.foreground", T(Ink)),
        ("title_bar.background", T(Panel)),
        ("title_bar.border", T(Hair)),
        ("status_bar.background", T(Panel)),
        ("status_bar.border", T(Hair)),
        ("sidebar.background", T(Panel)),
        ("sidebar.foreground", T(Ink)),
        ("sidebar.border", T(Hair)),
        ("sidebar.accent.background", T(Panel2)),
        ("sidebar.accent.foreground", T(Ink)),
        ("sidebar.primary.background", T(Plate)),
        ("sidebar.primary.foreground", T(OnPlate)),
        ("scrollbar.background", T(Panel)),
        ("scrollbar.thumb.background", T(Hair)),
        ("scrollbar.thumb.hover.background", T(Muted)),
        ("switch.background", T(Hair)),
        ("switch.thumb.background", T(Panel)),
        ("slider.background", T(Accent)),
        ("slider.thumb.background", T(Panel)),
        ("progress.bar.background", T(Accent)),
        ("skeleton.background", T(Panel2)),
        ("drag.border", T(Ring)),
        ("drop_target.background", T(Selection)),
        ("chart.1", At(Primary, S300, S300)),
        ("chart.2", At(Primary, S400, S400)),
        ("chart.3", At(Primary, S500, S500)),
        ("chart.4", At(Primary, S600, S600)),
        ("chart.5", At(Primary, S700, S700)),
        ("chart.bullish", At(Success, S600, S400)),
        ("chart.bearish", At(Error, S600, S400)),
        ("chart.grid", T(Faint)),
        ("base.red", At(Error, S500, S500)),
        ("base.red.light", At(Error, S200, S800)),
        ("base.green", At(Success, S500, S500)),
        ("base.green.light", At(Success, S200, S800)),
        ("base.yellow", At(Warning, S500, S500)),
        ("base.yellow.light", At(Warning, S200, S800)),
        ("base.blue", At(Primary, S500, S500)),
        ("base.blue.light", At(Primary, S200, S800)),
        ("base.cyan", At(Role::Tertiary, S500, S500)),
        ("base.cyan.light", At(Role::Tertiary, S200, S800)),
        ("base.magenta", At(Role::Secondary, S500, S500)),
        ("base.magenta.light", At(Role::Secondary, S200, S800)),
    ]
};

/// The colour `source` takes in `scheme` and `mode`, as Kit writes one: `#rrggbb`, or `#rrggbbaa` with an alpha.
fn hex(source: Source, scheme: &Scheme, mode: ThemeMode) -> String {
    let pick = |light, dark| match mode {
        ThemeMode::Light => light,
        ThemeMode::Dark => dark,
    };
    let color: Oklch = match source {
        Source::Token(token) => scheme.token(token, mode),
        Source::Shade(role, light, dark) => scheme.palette(role).shade(pick(light, dark)),
        Source::On(role, light, dark) => scheme.palette(role).contrast(pick(light, dark)),
        Source::Black(alpha) => return format!("#000000{alpha:02x}"),
    };
    color.to_hex()
}

/// A JSON string: `text` in quotes, with what JSON escapes escaped.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for letter in text.chars() {
        match letter {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            letter if u32::from(letter) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(letter));
            }
            letter => out.push(letter),
        }
    }
    out.push('"');
    out
}

/// One theme of the set: `scheme` in `mode`, the first of the set its default.
fn theme(scheme: &Scheme, mode: ThemeMode, is_default: bool) -> String {
    let mut colors = String::new();
    for (ix, (name, source)) in COLORS.iter().enumerate() {
        let comma = if ix + 1 == COLORS.len() { "" } else { "," };
        let _ = writeln!(
            colors,
            "        {}: {}{comma}",
            quoted(name),
            quoted(&hex(*source, scheme, mode))
        );
    }
    format!(
        "    {{\n      \"is_default\": {is_default},\n      \"name\": {},\n      \"mode\": {},\n      \"font.family\": {},\n      \"mono_font.family\": {},\n      \"radius\": 0,\n      \"radius.lg\": 0,\n      \"window.radius\": 0,\n      \"shadow\": false,\n      \"colors\": {{\n{colors}      }}\n    }}",
        quoted(&format!("{} {}", scheme.name(), mode.name())),
        quoted(mode.name()),
        quoted(SANS),
        quoted(MONO),
    )
}

/// The JSON of a GPUI Kit `ThemeSet` named `name` with a light and a dark theme for each of `schemes`, named
/// `{scheme} light` and `{scheme} dark`; the first light theme is the default. Kit's corners are square and its shadows
/// off, as saseon draws. Kit's fonts are saseon's: Inter Tight, and `JetBrains` Mono for code; an app that loads the theme
/// loads those fonts too (`saseon-assets` has them).
pub fn theme_set(name: &str, schemes: &[&Scheme]) -> String {
    let themes: Vec<String> = schemes
        .iter()
        .enumerate()
        .flat_map(|(ix, scheme)| {
            ThemeMode::ALL
                .into_iter()
                .map(move |mode| theme(scheme, mode, ix == 0 && mode == ThemeMode::Light))
        })
        .collect();
    format!(
        "{{\n  \"$schema\": {},\n  \"name\": {},\n  \"author\": \"saseon\",\n  \"url\": \"https://saseon.xiyo.dev\",\n  \"themes\": [\n{}\n  ]\n}}\n",
        quoted(SCHEMA),
        quoted(name),
        themes.join(",\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_saseon_set_keeps_its_colours() {
        insta::assert_snapshot!("saseon", theme_set("saseon", &Scheme::ALL));
    }

    #[test]
    fn every_name_kit_reads_is_written_once() {
        let mut names: Vec<&str> = COLORS.iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        let count = names.len();
        names.dedup();
        assert_eq!(names.len(), count, "no colour is written twice");
    }

    #[test]
    fn a_name_is_escaped() {
        assert!(
            theme_set("a \"quoted\" name", &[&Scheme::SASEON])
                .contains("\"a \\\"quoted\\\" name\"")
        );
    }
}
