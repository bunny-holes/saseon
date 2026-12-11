// Reads what the page shows out of the repository's own files when the page is built, so the page cannot drift from
// them: a name it looks for and does not find stops the build.

/** One colour of a theme. */
export interface Token {
  name: string;
  hex: string;
}

/** One icon: its name in `Icon` and its drawing, in the colour of the text around it. */
export interface Glyph {
  name: string;
  svg: string;
}

/** The `rgb(0x…)` colours of `Theme::light()` or `Theme::dark()` in src/theme.rs, in the order they are written. */
export function palette(themeRs: string, look: "light" | "dark"): Token[] {
  const body = between(themeRs, `pub fn ${look}() -> Self {`, "\n    }\n", "src/theme.rs");
  const tokens = [...body.matchAll(/(\w+): rgb\(0x([0-9a-f]{6})\)/g)].map(([, name, hex]) => ({
    name,
    hex: `#${hex}`,
  }));
  if (tokens.length === 0) throw new Error(`src/theme.rs: Theme::${look}() has no rgb colours`);
  return tokens;
}

/** Every icon in the order of `Icon::ALL` (src/assets.rs). `files` holds the SVGs of assets/icons by file name. */
export function glyphs(assetsRs: string, files: Record<string, string>): Glyph[] {
  const all = between(assetsRs, "pub const ALL", "];", "src/assets.rs");
  return [...all.matchAll(/Icon::(\w+)/g)].map(([, name]) => {
    const file = new RegExp(`Icon::${name} => "icons/([\\w-]+\\.svg)"`).exec(assetsRs)?.[1];
    const svg = file && files[file];
    if (!svg) throw new Error(`src/assets.rs: no SVG for Icon::${name}`);
    return { name, svg: svg.replaceAll('"#000"', '"currentColor"') };
  });
}

/**
 * The top-level Rust item whose first line starts with `head` (`fn run(`, with or without `pub`), as written: its doc
 * comment and attributes, down to the closing brace in the first column.
 */
export function rustItem(source: string, head: string, path: string): string {
  const lines = source.split("\n");
  const start = lines.findIndex((line) => line.replace(/^pub(\(crate\))? /, "").startsWith(head));
  if (start < 0) throw new Error(`${path}: no ${head}`);
  let from = start;
  while (from > 0 && /^(#\[|\/\/\/)/.test(lines[from - 1])) from -= 1;
  const end = lines.findIndex((line, index) => index > start && line === "}");
  if (end < 0) throw new Error(`${path}: ${head} does not end`);
  return lines.slice(from, end + 1).join("\n");
}

/** The lines of a manifest or stylesheet that start with one of `starts`, in the order of `starts`. */
export function linesStarting(source: string, starts: string[], path: string): string[] {
  const lines = source.split("\n");
  return starts.map((start) => {
    const line = lines.find((candidate) => candidate.startsWith(start));
    if (line === undefined) throw new Error(`${path}: no line starts with ${start}`);
    return line;
  });
}

/** The `version` of the first `[package]` in a Cargo.toml. */
export function crateVersion(cargoToml: string): string {
  const version = /^version = "([^"]+)"$/m.exec(cargoToml)?.[1];
  if (!version) throw new Error("Cargo.toml: no version");
  return version;
}

function between(text: string, start: string, end: string, path: string): string {
  const from = text.indexOf(start);
  const to = from < 0 ? -1 : text.indexOf(end, from + start.length);
  if (to < 0) throw new Error(`${path}: no ${start}`);
  return text.slice(from + start.length, to);
}
