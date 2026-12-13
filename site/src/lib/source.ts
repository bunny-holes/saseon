// Reads what the page shows out of the repository's own files when the page is built, so the page cannot drift from
// them: a name it looks for and does not find stops the build.

/** One icon: its name in `Icon` and its drawing, in the colour of the text around it. */
export interface Glyph {
  name: string;
  svg: string;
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

/** One step of a role's palette: its number (50 to 950) and its OKLCH colour as written. */
export interface Shade {
  shade: number;
  oklch: string;
}

/**
 * A role of Skeleton's colour system (primary, surface …) and its eleven shades. A role that takes another's shades
 * (secondary as the surface greys) names it in `same`.
 */
export interface Ramp {
  role: string;
  shades: Shade[];
  same?: string;
}

/** A colour scheme, Skeleton's theme: its name, which is its `data-theme`, and its seven roles. */
export interface Scheme {
  name: string;
  ramps: Ramp[];
}

/** A token as a pair of palette colours: the one it takes in light and the one in dark (`surface-950`). */
export interface Pairing {
  name: string;
  light: string;
  dark: string;
}

/**
 * The schemes of web/themes in the order src/theme.rs gives them, each read from its file (`files` holds them by file
 * name). A scheme with no file, or a file with no scheme, stops the build.
 */
export function schemes(themeRs: string, files: Record<string, string>): Scheme[] {
  const names = [...themeRs.matchAll(/^        name: "(\w+)",$/gm)].map(([, name]) => name);
  if (names.length === 0) throw new Error("src/theme.rs: no Scheme has a name");
  const stray = Object.keys(files).find((file) => !names.includes(file.replace(/\.css$/, "")));
  if (stray) throw new Error(`web/themes/${stray}: src/theme.rs has no Scheme of that name`);
  return names.map((name) => {
    const path = `web/themes/${name}.css`;
    const css = files[`${name}.css`];
    if (!css)
      throw new Error(`${path}: src/theme.rs has Scheme ${name} and there is no file for it`);
    if (!css.includes(`[data-theme="${name}"]`))
      throw new Error(`${path}: not taken with data-theme="${name}"`);
    return { name, ramps: ramps(css, path) };
  });
}

/** The roles a scheme's file gives a palette, in the order they are written, each with its eleven shades. */
function ramps(css: string, path: string): Ramp[] {
  const found = new Map<string, Shade[]>();
  const same = new Map<string, string>();
  for (const [, role, shade, value] of css.matchAll(/--color-([a-z]+)-(\d+): (.+);/g)) {
    const oklch = /^oklch\(([^)]+)\)$/.exec(value)?.[1];
    const other = /^var\(--color-([a-z]+)-\d+\)$/.exec(value)?.[1];
    if (!oklch && !other)
      throw new Error(
        `${path}: --color-${role}-${shade} is neither an oklch nor another role's shade`,
      );
    if (other) same.set(role, other);
    found.set(role, [...(found.get(role) ?? []), { shade: Number(shade), oklch: oklch ?? "" }]);
  }
  const all = [...found].map(([role, shades]) => {
    const other = same.get(role);
    const taken = other ? found.get(other) : shades;
    if (!taken) throw new Error(`${path}: ${role} takes the shades of ${other}, which has none`);
    return { role, shades: taken, ...(other ? { same: other } : {}) };
  });
  const short = all.find(({ shades }) => shades.length !== 11);
  if (all.length !== 7 || short)
    throw new Error(
      `${path}: ${short?.role ?? "a scheme"} has no eleven shades, or there are not seven roles`,
    );
  return all;
}

/**
 * The tokens `Theme::new` in src/theme.rs pairs out of a scheme, as pairs of palette colours: `ground:
 * surface(Shade::S200, Shade::S950)` is surface-200 in light and surface-950 in dark.
 */
export function themePairs(themeRs: string): Pairing[] {
  const body = between(
    themeRs,
    "pub fn new(scheme: &'static Scheme, look: Look) -> Self {",
    "\n    }\n",
    "src/theme.rs",
  );
  const roles: Record<string, string> = {
    surface: "surface",
    primary: "primary",
    on_primary: "primary-contrast",
  };
  const pairs = [...body.matchAll(/(\w+): (\w+)\(Shade::S(\d+), Shade::S(\d+)\)/g)].map(
    ([, name, pick, light, dark]) => {
      const role = roles[pick];
      if (!role)
        throw new Error(
          `src/theme.rs: Theme::new pairs ${name} with ${pick}, which the page does not know`,
        );
      return { name, light: `${role}-${light}`, dark: `${role}-${dark}` };
    },
  );
  if (pairs.length === 0) throw new Error("src/theme.rs: Theme::new pairs no token");
  // The tokens a theme pairs when asked, each a method: `pub fn signal(&self) -> Hsla { self.pair(Role::Primary,
  // Shade::S700, Shade::S400) }`, or `on_pair` for the colour of text on one.
  const asked = [
    ...themeRs.matchAll(
      /pub fn (\w+)\(&self\) -> Hsla \{\s*self\.(pair|on_pair)\(Role::(\w+), Shade::S(\d+), Shade::S(\d+)\)/g,
    ),
  ].map(([, name, pick, role, light, dark]) => {
    const palette = role.toLowerCase() + (pick === "on_pair" ? "-contrast" : "");
    return { name, light: `${palette}-${light}`, dark: `${palette}-${dark}` };
  });
  return [...pairs, ...asked];
}

/**
 * The tokens of web/line.css's :root (and [data-theme]) as pairs of palette colours. A token derived by mixing (`--accent-hover`) is not a
 * pair and is left out.
 */
export function pairings(lineCss: string): Pairing[] {
  const root = between(lineCss, "[data-theme] {", "\n}", "web/line.css");
  return [...root.matchAll(/^\s*--([\w-]+): (.+);$/gm)]
    .filter(([, , value]) => !value.startsWith("color-mix("))
    .map(([, name, value]) => {
      const both = /^light-dark\(var\(--color-([\w-]+)\), var\(--color-([\w-]+)\)\)$/.exec(value);
      if (both) return { name, light: both[1], dark: both[2] };
      // Skeleton's own pairing, surface-950-50: the first shade in light, the second in dark.
      const pair = /^var\(--color-([a-z]+)-(\d+)-(\d+)\)$/.exec(value);
      if (pair) return { name, light: `${pair[1]}-${pair[2]}`, dark: `${pair[1]}-${pair[3]}` };
      const one = /^var\(--color-([\w-]+)\)$/.exec(value);
      if (one) return { name, light: one[1], dark: one[1] };
      throw new Error(`web/line.css: --${name} is not a pair of palette colours`);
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
