//! The line language for pages that a server writes, with no Tailwind, no Skeleton and nothing to build: one
//! [`stylesheet`] of a scheme, the tokens of `line.css` and the parts of `page.css`, the [`SCRIPT`] that makes those
//! parts easier, and the [`FONTS`]. A server serves them under addresses of its own.
//!
//! ```
//! use saseon_web::{Scheme, stylesheet};
//!
//! let css = stylesheet(Scheme::Saseon, "/fonts/");
//! assert!(css.contains("--accent:") && css.contains("/fonts/inter-tight-400.ttf"));
//! ```
#![forbid(unsafe_code)]

use std::fmt::Write as _;

/// The tokens every part reads, in the same file as the line language for Tailwind.
const LINE: &str = include_str!("../line.css");
const PARTS: &str = include_str!("../page.css");

/// What the parts do beyond links and forms: a module whose functions a page calls, with words in its own language.
pub const SCRIPT: &str = include_str!("../page.js");

/// A colour scheme of saseon's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Scheme {
    /// Apricot on white panels and warm paper.
    #[default]
    Saseon,
    /// Blue on cool greys.
    Silseon,
    /// Amber on ink and paper.
    Gwangseon,
    /// A clear orange on warm paper.
    Jikseon,
    /// Coral on warm paper.
    Gokseon,
    /// A fresh green on warm paper.
    Neungseon,
}

/// A font the line language is drawn in.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Font {
    /// The name of its file.
    pub file: &'static str,
    /// Its family, as the stylesheet calls it.
    pub family: &'static str,
    /// Its weight, as CSS counts it.
    pub weight: u16,
    /// The file, in TrueType.
    pub bytes: &'static [u8],
}

macro_rules! font {
    ($file:literal, $family:literal, $weight:literal) => {
        Font {
            file: $file,
            family: $family,
            weight: $weight,
            bytes: include_bytes!(concat!("../../assets/fonts/", $file)),
        }
    };
}

/// The fonts, under the SIL Open Font License. What they have no letters for, the reader's own fonts have.
pub const FONTS: [Font; 6] = [
    font!("chakra-petch-600.ttf", "Chakra Petch", 600),
    font!("inter-tight-400.ttf", "Inter Tight", 400),
    font!("inter-tight-500.ttf", "Inter Tight", 500),
    font!("inter-tight-600.ttf", "Inter Tight", 600),
    font!("jetbrains-mono-400.ttf", "JetBrains Mono", 400),
    font!("jetbrains-mono-500.ttf", "JetBrains Mono", 500),
];

impl Scheme {
    /// Its colours: the seven roles, each in eleven shades with what is written on them.
    const fn colours(self) -> &'static str {
        match self {
            Self::Saseon => include_str!("../themes/saseon.css"),
            Self::Silseon => include_str!("../themes/silseon.css"),
            Self::Gwangseon => include_str!("../themes/gwangseon.css"),
            Self::Jikseon => include_str!("../themes/jikseon.css"),
            Self::Gokseon => include_str!("../themes/gokseon.css"),
            Self::Neungseon => include_str!("../themes/neungseon.css"),
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Saseon => "saseon",
            Self::Silseon => "silseon",
            Self::Gwangseon => "gwangseon",
            Self::Jikseon => "jikseon",
            Self::Gokseon => "gokseon",
            Self::Neungseon => "neungseon",
        }
    }
}

/// The whole stylesheet of a page in `scheme`. The [`FONTS`] are under the address `fonts`, each by the name of its file.
#[must_use]
pub fn stylesheet(scheme: Scheme, fonts: &str) -> String {
    let mut css = String::with_capacity(48 * 1024);
    for Font {
        file,
        family,
        weight,
        ..
    } in FONTS
    {
        let _ = writeln!(
            css,
            "@font-face {{ font-family: \"{family}\"; font-weight: {weight}; font-display: swap; src: url(\"{fonts}{file}\") format(\"truetype\"); }}"
        );
    }
    // A scheme other than the default is one a page asks for by name. Here it is the page's own.
    let chosen = format!("[data-theme=\"{}\"] {{", scheme.name());
    css.push_str(&scheme.colours().replacen(&chosen, ":root {", 1));
    css.push_str(&pairs());
    css.push_str(tokens());
    css.push_str(&families());
    css.push_str(PARTS);
    css
}

/// Skeleton's pairs, a shade in light and its mirror in dark, which the tokens are taken from.
fn pairs() -> String {
    const SHADES: [u16; 11] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950];
    let mut css = String::from("\n:root {\n");
    for role in ["primary", "surface"] {
        for (light, dark) in SHADES.iter().zip(SHADES.iter().rev()) {
            let _ = writeln!(
                css,
                "  --color-{role}-{light}-{dark}: light-dark(var(--color-{role}-{light}), var(--color-{role}-{dark}));"
            );
        }
    }
    css + "}\n"
}

/// The tokens as `line.css` declares them, on the page and on a box with a scheme of its own.
fn tokens() -> &'static str {
    const BEGINS: &str = ":root,\n[data-theme] {";
    let from = LINE
        .find(BEGINS)
        .expect("line.css declares its tokens on the page");
    let block = &LINE[from..];
    let ends = block.find("\n}\n").expect("the block of the tokens ends");
    &block[..ends + 3]
}

/// The families of the fonts, which `line.css` declares for Tailwind.
fn families() -> String {
    let lines = LINE
        .lines()
        .filter(|line| line.trim_start().starts_with("--font-"));
    let lines: String = lines.flat_map(|line| [line, "\n"]).collect();
    format!("\n:root {{\n{lines}}}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_token_a_part_reads_is_declared() {
        for scheme in [
            Scheme::Saseon,
            Scheme::Jikseon,
            Scheme::Gokseon,
            Scheme::Neungseon,
            Scheme::Silseon,
            Scheme::Gwangseon,
        ] {
            let css = stylesheet(scheme, "/");
            for read in css.split("var(").skip(1) {
                let name = read.split([')', ',']).next().unwrap_or_default();
                assert!(
                    css.contains(&format!("{name}:")),
                    "{scheme:?}: {name} is nowhere"
                );
            }
        }
    }

    #[test]
    fn nothing_is_left_that_only_tailwind_reads() {
        let css = stylesheet(Scheme::Silseon, "/f/");
        for rule in [
            "@theme",
            "@utility",
            "@custom-variant",
            "@import",
            "--value(",
        ] {
            assert!(!css.contains(rule), "{rule}");
        }
        assert!(css.contains("--font-mono:") && css.contains("url(\"/f/jetbrains-mono-500.ttf\")"));
        assert!(css.contains(":root {\n  --color-primary-50:"));
    }

    #[test]
    fn the_fonts_are_there() {
        for font in FONTS {
            assert_eq!(font.bytes[..4], [0, 1, 0, 0], "{}", font.file);
        }
    }
}
