//! The homepage's own pairs. `site/` has no tests of its own, so the crate checks the colours it writes text in: each
//! colour a file under `site/src` sets in a `class`, what it stands on there, and WCAG's contrast for it (1.4.3), in every
//! scheme and look. A file that writes a colour not listed here fails the test, and so does a line here that no file
//! writes any more.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::test::{self, Need, Pair};
use crate::theme::{Role, Scheme, Theme, ThemeMode};

const LOOKS: [(ThemeMode, &str); 2] = [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")];

const INK_PAGE: &str = "ink on ground: the page's text, titles, links and code";
const MUTED_PAGE: &str =
    "muted on ground: the hero's lede, notes, figures, steps, captions, the colophon";
const INK_BOX: &str = "ink on panel: text in a box, names and code, the line command";
const MUTED_BOX: &str = "muted on panel: details in a box, micro lines, code comments";
const INK_HOVER: &str = "ink on panel2: an icon under the pointer";
const MUTED_HOVER: &str = "muted on panel2: an icon's name under the pointer, an address bar";
const ON_PLATE: &str = "onplate on plate: the part one reads, in the list of them";

/// The pairs the homepage writes text in: what they are, the token of the text, the token under it, and what it needs.
const PAIRS: [(&str, &str, &str, Need); 7] = [
    (INK_PAGE, "ink", "ground", Need::Text),
    (MUTED_PAGE, "muted", "ground", Need::Text),
    (INK_BOX, "ink", "panel", Need::Text),
    (MUTED_BOX, "muted", "panel", Need::Text),
    (INK_HOVER, "ink", "panel2", Need::Text),
    (MUTED_HOVER, "muted", "panel2", Need::Text),
    (ON_PLATE, "onplate", "plate", Need::Text),
];

/// Where each pair is written: a file, by its path from `site/src`, and a pair it writes text in.
const WRITTEN: &[(&str, &str)] = &[
    ("lib/Bar.svelte", INK_PAGE),
    ("lib/Bar.svelte", MUTED_PAGE),
    ("lib/Code.svelte", MUTED_BOX),
    ("lib/Colour.svelte", INK_BOX),
    ("lib/Colour.svelte", MUTED_BOX),
    ("lib/Device.svelte", INK_BOX),
    ("lib/Device.svelte", MUTED_BOX),
    ("lib/Device.svelte", MUTED_HOVER),
    ("lib/Dots.svelte", INK_BOX),
    ("lib/Dots.svelte", INK_PAGE),
    ("lib/Dots.svelte", MUTED_BOX),
    ("lib/Dots.svelte", MUTED_PAGE),
    ("lib/Drawing.svelte", INK_BOX),
    ("lib/Drawing.svelte", MUTED_BOX),
    ("lib/Example.svelte", INK_PAGE),
    ("lib/Example.svelte", MUTED_PAGE),
    ("lib/Example.svelte", ON_PLATE),
    ("lib/Figures.svelte", MUTED_PAGE),
    ("lib/Form.svelte", INK_BOX),
    ("lib/Form.svelte", MUTED_BOX),
    ("lib/Hero.svelte", INK_BOX),
    ("lib/Hero.svelte", INK_PAGE),
    ("lib/Hero.svelte", MUTED_PAGE),
    ("lib/Icons.svelte", INK_BOX),
    ("lib/Icons.svelte", INK_HOVER),
    ("lib/Icons.svelte", MUTED_BOX),
    ("lib/Icons.svelte", MUTED_HOVER),
    ("lib/Index.svelte", INK_PAGE),
    ("lib/Index.svelte", MUTED_PAGE),
    ("lib/Kit.svelte", INK_PAGE),
    ("lib/Kit.svelte", MUTED_PAGE),
    ("lib/Masthead.svelte", INK_PAGE),
    ("lib/Masthead.svelte", MUTED_PAGE),
    ("lib/Note.svelte", INK_PAGE),
    ("lib/Note.svelte", MUTED_PAGE),
    ("lib/PartLink.svelte", INK_PAGE),
    ("lib/PartLink.svelte", MUTED_PAGE),
    ("lib/PartsNav.svelte", INK_PAGE),
    ("lib/PartsNav.svelte", MUTED_PAGE),
    ("lib/PartsNav.svelte", ON_PLATE),
    ("lib/Platforms.svelte", INK_PAGE),
    ("lib/Platforms.svelte", MUTED_PAGE),
    ("lib/Principles.svelte", MUTED_PAGE),
    ("lib/Screens.svelte", INK_PAGE),
    ("lib/Screens.svelte", MUTED_PAGE),
    ("lib/Section.svelte", MUTED_PAGE),
    ("lib/Shot.svelte", INK_PAGE),
    ("lib/Shot.svelte", MUTED_PAGE),
    ("lib/Step.svelte", INK_PAGE),
    ("lib/Step.svelte", MUTED_PAGE),
    ("lib/Type.svelte", INK_BOX),
    ("lib/Type.svelte", MUTED_BOX),
    ("lib/Use.svelte", INK_BOX),
    ("lib/Use.svelte", MUTED_BOX),
    ("routes/+page.svelte", INK_PAGE),
    ("routes/+page.svelte", MUTED_PAGE),
    ("routes/parts/+page.svelte", INK_BOX),
    ("routes/parts/+page.svelte", MUTED_BOX),
    ("routes/parts/+page.svelte", MUTED_PAGE),
    ("routes/parts/[part]/+page.svelte", INK_BOX),
    ("routes/parts/[part]/+page.svelte", INK_PAGE),
    ("routes/parts/[part]/+page.svelte", MUTED_BOX),
    ("routes/parts/[part]/+page.svelte", MUTED_PAGE),
];

/// The pairs under what they need, by scheme and look, each with the issue that is to bring it up: none today. A new one
/// fails the test, and so does one of these once it passes.
const UNDER: [(&str, ThemeMode, &str); 0] = [];

/// Every Svelte file under `site/src`, by its path from there with `/` between the parts, and what it says.
fn svelte_files() -> Vec<(String, String)> {
    fn walk(dir: &Path, root: &Path, files: &mut Vec<(String, String)>) {
        for entry in fs::read_dir(dir).expect("the folders of site/src can be read") {
            let path = entry.expect("a folder's entry can be read").path();
            if path.is_dir() {
                walk(&path, root, files);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "svelte")
            {
                let name = path
                    .strip_prefix(root)
                    .expect("the walk stays under site/src")
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/");
                let source = fs::read_to_string(&path).expect("a Svelte file is UTF-8 text");
                files.push((name, source));
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("site/src");
    let mut files = Vec::new();
    walk(&root, &root, &mut files);
    files.sort();
    files
}

/// The values of a file's `class` attributes: what is between the quotes of `class="…"`, or the braces of `class={…}`.
fn class_values(source: &str) -> Vec<&str> {
    let mut values = Vec::new();
    let mut rest = source;
    while let Some(start) = rest.find("class=") {
        rest = &rest[start + "class=".len()..];
        let Some(open) = rest.chars().next().filter(|open| matches!(open, '"' | '{')) else {
            continue;
        };
        let value = &rest[1..];
        let end = if open == '"' {
            value.find('"')
        } else {
            let mut depth = 1;
            value.char_indices().find_map(|(index, c)| {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                (depth == 0).then_some(index)
            })
        }
        .expect("a class attribute is closed");
        values.push(&value[..end]);
        rest = &value[end..];
    }
    values
}

/// A class without its variants and its `!`: `[&_dd]:text-muted` is `text-muted`, `hover:text-ink!` is `text-ink`.
fn utility(word: &str) -> &str {
    let word = word.trim_end_matches(':');
    let (mut depth, mut start) = (0, 0);
    for (index, c) in word.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            ':' if depth == 0 => start = index + 1,
            _ => {}
        }
    }
    word[start..].trim_matches('!')
}

/// Whether `text-{name}` sets a colour: a token, a token with an alpha (`muted/60`) or a palette's shade
/// (`primary-500`). The other `text-` utilities set a size or an alignment.
fn is_colour(name: &str) -> bool {
    let base = name.split_once('/').map_or(name, |(base, _)| base);
    Theme::new(&Scheme::SASEON, ThemeMode::Light)
        .tokens()
        .iter()
        .any(|(token, _)| *token == base)
        || Role::ALL.iter().any(|role| {
            base.strip_prefix(role.name())
                .is_some_and(|shade| shade.starts_with('-'))
        })
}

/// The colours a Svelte file writes text in, by the name of the token: `text-{colour}`, and the classes of
/// `web/line.css` and the page that set one. `micro` is muted; `link`, `cmd-line` and `cmd-ghost` are ink;
/// `cmd-primary` is onaccent.
fn colours_written(source: &str) -> BTreeSet<&str> {
    let mut colours = BTreeSet::new();
    for value in class_values(source) {
        for word in value.split(|c: char| c.is_whitespace() || "\"'{}(),".contains(c)) {
            let class = utility(word);
            colours.extend(match class {
                "micro" => Some("muted"),
                "link" | "cmd-line" | "cmd-ghost" => Some("ink"),
                "cmd-primary" => Some("onaccent"),
                _ => class
                    .strip_prefix("text-")
                    .filter(|colour| is_colour(colour)),
            });
        }
    }
    colours
}

/// The token of the text a pair is written in.
fn fore(what: &str) -> &'static str {
    let Some((_, fore, _, _)) = PAIRS.iter().find(|(pair, ..)| *pair == what) else {
        panic!("{what} is one of the homepage's pairs")
    };
    fore
}

fn token(theme: &Theme, name: &str) -> gpui::Hsla {
    let Some((_, color)) = theme.tokens().into_iter().find(|(token, _)| *token == name) else {
        panic!("the theme has a token named {name}")
    };
    color
}

#[test]
fn a_class_is_read_without_its_variants_and_only_a_colour_counts() {
    let source = r#"<p class="micro [&_dd]:text-muted text-[15px] hover:text-ink!"><b class={{ "text-onaccent": on }}></b>
<a class={["link", "text-sm text-primary-500"]}>text-accent</a>"#;
    assert_eq!(
        colours_written(source),
        BTreeSet::from(["ink", "muted", "onaccent", "primary-500"])
    );
}

#[test]
fn every_colour_the_homepage_writes_is_listed_with_what_it_stands_on() {
    let files = svelte_files();
    let written: BTreeSet<(&str, &str)> = files
        .iter()
        .flat_map(|(path, source)| {
            colours_written(source)
                .into_iter()
                .map(move |colour| (path.as_str(), colour))
        })
        .collect();
    let listed: BTreeSet<(&str, &str)> = WRITTEN
        .iter()
        .map(|(path, what)| (*path, fore(what)))
        .collect();
    let unlisted: Vec<_> = written.difference(&listed).collect();
    assert!(
        unlisted.is_empty(),
        "site/src writes text in colours WRITTEN does not list with what they stand on: {unlisted:?}"
    );
    let gone: Vec<_> = listed.difference(&written).collect();
    assert!(
        gone.is_empty(),
        "WRITTEN lists colours site/src no longer writes: {gone:?}"
    );
    for (what, ..) in PAIRS {
        assert!(
            WRITTEN.iter().any(|(_, written)| *written == what),
            "a file of site/src writes {what}"
        );
    }
}

#[test]
fn every_pair_the_homepage_writes_has_the_contrast_it_needs_or_is_known_not_to() {
    let mut table = String::new();
    for scheme in Scheme::ALL {
        for (look, look_name) in LOOKS {
            let theme = Theme::new(scheme, look);
            let pairs = PAIRS.map(|(what, fore, back, need)| {
                Pair::new(what, token(&theme, fore), token(&theme, back), need)
            });
            table.push_str(scheme.name());
            table.push(' ');
            table.push_str(look_name);
            table.push('\n');
            table.push_str(&test::contrast_table(&pairs));
            let under: BTreeSet<&str> = pairs
                .iter()
                .filter(|pair| !pair.passes())
                .map(crate::test::Pair::what)
                .collect();
            let known: BTreeSet<&str> = UNDER
                .into_iter()
                .filter(|(name, known_look, _)| *name == scheme.name() && *known_look == look)
                .map(|(_, _, what)| what)
                .collect();
            assert_eq!(
                under,
                known,
                "{} {look_name}: the homepage's pairs under what they need",
                scheme.name()
            );
        }
    }
    insta::assert_snapshot!("contrast", table);
}
