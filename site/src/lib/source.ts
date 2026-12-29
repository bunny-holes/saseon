// Reads what the page shows out of the repository's own files when the page is built, so the page cannot drift from
// them: a name it looks for and does not find stops the build.

/** One icon: its name in `IconName` and its drawing, in the colour of the text around it. */
export interface Glyph {
  name: string;
  svg: string;
}

/** Every glyph saseon draws, in the order of `IconName::DRAWN` (assets/src/icon.rs). `files` holds the SVGs of assets/icons by file name. */
export function glyphs(iconRs: string, files: Record<string, string>): Glyph[] {
  const all = between(iconRs, "pub const DRAWN", "];", "assets/src/icon.rs");
  return [...all.matchAll(/IconName::(\w+)/g)].map(([, name]) => {
    const file = new RegExp(`IconName::${name} => "icons/([\\w-]+\\.svg)"`).exec(iconRs)?.[1];
    const svg = file && files[file];
    if (!svg) throw new Error(`assets/src/icon.rs: no SVG for IconName::${name}`);
    return { name, svg: svg.replaceAll('"#000"', '"currentColor"') };
  });
}

/**
 * The top-level Rust item whose first line starts with `head` (`fn run(`, with or without `pub`), as written: its doc
 * comment and attributes, down to the closing brace in the first column.
 */
export function rustItem(source: string, head: string, path: string): string {
  return rustItemHolding(source, head, "", path);
}

/**
 * Like {@link rustItem}, the first such item that holds a line starting with `inner` after its indent: the
 * `impl Theme {` block with `pub fn change(` in it.
 */
export function rustItemHolding(source: string, head: string, inner: string, path: string): string {
  const lines = source.split("\n");
  for (let start = 0; start < lines.length; start += 1) {
    if (!lines[start].replace(/^pub(\(\w+\))? /, "").startsWith(head)) continue;
    const end = lines.findIndex((line, index) => index > start && line === "}");
    if (end < 0) throw new Error(`${path}: ${head} does not end`);
    if (!lines.slice(start, end).some((line) => line.trimStart().startsWith(inner))) continue;
    let from = start;
    while (from > 0 && /^(#\[|\/\/\/)/.test(lines[from - 1])) from -= 1;
    return lines.slice(from, end + 1).join("\n");
  }
  throw new Error(`${path}: no ${head}${inner && ` holding ${inner}`}`);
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

/**
 * A dependency line of the gallery's manifest as an app writes it: the path inside this repository becomes `source`, the
 * repository and its tag. A line with no path stops the build.
 */
export function asApp(line: string, source: string, path: string): string {
  const app = line.replace(/path = "[^"]+"/, source);
  if (app === line) throw new Error(`${path}: ${line} has no path`);
  return app;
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
 * The schemes of web/themes in the order theme/src/scheme.rs gives them, each read from its file (`files` holds them by
 * file name). A scheme with no file, or a file with no scheme, stops the build.
 */
export function schemes(schemeRs: string, files: Record<string, string>): Scheme[] {
  const names = [...schemeRs.matchAll(/pub const \w+: Self = Self::new\("(\w+)"/g)].map(
    ([, name]) => name,
  );
  if (names.length === 0) throw new Error("theme/src/scheme.rs: no Scheme has a name");
  const stray = Object.keys(files).find((file) => !names.includes(file.replace(/\.css$/, "")));
  if (stray) throw new Error(`web/themes/${stray}: theme/src/scheme.rs has no Scheme of that name`);
  return names.map((name) => {
    const path = `web/themes/${name}.css`;
    const css = files[`${name}.css`];
    if (!css)
      throw new Error(
        `${path}: theme/src/scheme.rs has Scheme ${name} and there is no file for it`,
      );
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
 * The tokens `Token::pairing` in theme/src/token.rs pairs out of a scheme, by the names `Token::name` gives them, as
 * pairs of palette colours: `Self::Ground => Pairing::of(Surface, S200, S950)` is surface-200 in light and surface-950
 * in dark, and `Pairing::on` the colour of text on those shades.
 */
export function themePairs(tokenRs: string): Pairing[] {
  const token = tokenRs.slice(tokenRs.indexOf("impl Token {"));
  const names = new Map(
    [
      ...between(token, "pub const fn name(self)", "\n    }\n", "theme/src/token.rs").matchAll(
        /Self::(\w+) => "(\w+)"/g,
      ),
    ].map(([, variant, name]) => [variant, name]),
  );
  const body = between(token, "pub const fn pairing(self)", "\n    }\n", "theme/src/token.rs");
  const pairs = [
    ...body.matchAll(/((?:Self::\w+(?: \| )?)+) => Pairing::(of|on)\((\w+), S(\d+), S(\d+)\)/g),
  ].flatMap(([, variants, kind, role, light, dark]) => {
    const colour = role.toLowerCase() + (kind === "on" ? "-contrast" : "");
    return [...variants.matchAll(/Self::(\w+)/g)].map(([, variant]) => {
      const name = names.get(variant);
      if (!name) throw new Error(`theme/src/token.rs: Token::${variant} has no name`);
      return { name, light: `${colour}-${light}`, dark: `${colour}-${dark}` };
    });
  });
  if (pairs.length === 0) throw new Error("theme/src/token.rs: Token::pairing pairs no token");
  return pairs;
}

/**
 * The tokens of web/line.css's :root (and [data-theme]) as pairs of palette colours. A token derived by mixing
 * (`--accent-hover`) and the black of a shadow (`--shadow`) are no pairs and are left out.
 */
export function pairings(lineCss: string): Pairing[] {
  const root = between(lineCss, "[data-theme] {", "\n}", "web/line.css");
  return [...root.matchAll(/^\s*--([\w-]+): (.+);$/gm)]
    .filter(([, , value]) => !value.startsWith("color-mix(") && !value.includes("rgb(0 0 0 / "))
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

/** One step of form: its name in the crate, and its number in pixels, milliseconds or shares of one. */
export interface FormStep {
  name: string;
  value: number;
}

/** The steps of `scale` (`Chamfer`, `Lift`, `Stroke`, `Pace`) in theme/src/form.rs, each with what its `read` (`px`, `ms`) gives. */
export function formSteps(formRs: string, scale: string, read: string): FormStep[] {
  const path = "theme/src/form.rs";
  const item = between(formRs, `impl ${scale} {`, "\n}\n", path);
  const body = between(`${item}\n`, `pub const fn ${read}(self)`, "\n    }\n", path);
  const steps = [...body.matchAll(/Self::(\w+) => ([\d.]+)/g)].map(([, name, value]) => ({
    name,
    value: Number(value),
  }));
  if (steps.length === 0) throw new Error(`${path}: ${scale}::${read} gives no step a number`);
  return steps;
}

/** A screen of dots, counted in half steps of its lattice from the top left of its picture: which are lit, and the room
 * round its name, in which none stands. */
export interface DotScreen {
  lit: [x: number, y: number][];
  room?: { left: number; top: number; right: number; bottom: number };
}

/**
 * The screens a test of the crate draws in letters (src/board/snapshots/saseon__board__dots__tests__dots.snap), by the
 * line over each. `@` is a lit dot and `.` one of the field; where neither stands on the lattice is the name's room.
 */
export function dotScreens(snapshot: string): Record<string, DotScreen> {
  const path = "src/board/snapshots/saseon__board__dots__tests__dots.snap";
  const pictures = snapshot.slice(snapshot.lastIndexOf("---\n") + 4).trimEnd();
  return Object.fromEntries(
    pictures.split("\n\n").map((picture) => {
      const [says, ...rows] = picture.split("\n");
      const lit: DotScreen["lit"] = [];
      const free: DotScreen["lit"] = [];
      for (const [y, row] of rows.entries()) {
        for (let x = 0; x < row.length; x += 1) {
          if (row[x] === "@") lit.push([x, y]);
          // The first dot of the first row is one half step in, so a dot stands where the two add up to an odd number.
          else if (row[x] === " " && (x + y) % 2 === 1) free.push([x, y]);
        }
      }
      if (lit.length === 0) throw new Error(`${path}: no dot is lit under "${says}"`);
      const [across, down] = [free.map(([x]) => x), free.map(([, y]) => y)];
      const room = free.length > 0 && {
        left: Math.min(...across),
        top: Math.min(...down),
        right: Math.max(...across),
        bottom: Math.max(...down),
      };
      return [says, { lit, ...(room && { room }) }];
    }),
  );
}

/** The number a constant of a Rust file holds. */
export function rustNumber(source: string, name: string, path: string): number {
  const found = new RegExp(`const ${name}: \\w+ = ([\\d.]+);`).exec(source);
  if (!found) throw new Error(`${path}: no number ${name}`);
  return Number(found[1]);
}

/** One step of text: its name in the crate, its font and its measures in pixels. */
export interface TextStep {
  name: string;
  family: string;
  size: number;
  line: number;
}

/** The steps of text in theme/src/step.rs, in the order `Step::ALL` gives them. */
export function textSteps(stepRs: string): TextStep[] {
  const path = "theme/src/step.rs";
  const given = (read: string) => {
    const body = between(stepRs, `pub const fn ${read}(self)`, "\n    }\n", path);
    const arms = body.matchAll(/((?:\|?\s*Self::\w+\s*)+)=>\s*\{?\s*([\w.]+)/g);
    return new Map(
      [...arms].flatMap(([, names, value]) =>
        [...names.matchAll(/Self::(\w+)/g)].map(([, name]) => [name, value] as const),
      ),
    );
  };
  const [families, sizes, lines] = ["family", "size", "line_height"].map(given);
  const all = between(stepRs, "pub const ALL:", "];", path);
  return [...all.matchAll(/Self::(\w+)/g)].map(([, name]) => {
    const [family, size, line] = [families.get(name), sizes.get(name), lines.get(name)];
    if (!family || !size || !line) throw new Error(`${path}: Step::${name} is not whole`);
    return { name, family, size: Number(size), line: Number(line) };
  });
}

/** The characters saseon's own font is drawn for (xtask/src/lettering/drawing.rs), but for the small letters. */
export function lettering(drawingRs: string): string[] {
  const path = "xtask/src/lettering/drawing.rs";
  const drawn = ["CAPITALS", "FIGURES", "MARKS", "ACCENTED"].map((list) => {
    const rows = between(drawingRs, `const ${list}:`, "\n];", path);
    const letters = [...rows.matchAll(/\(\s*'(\\u\{[0-9a-f]+\}|\\?.)',/gu)].map(([, letter]) =>
      letter
        .replace(/\\u\{([0-9a-f]+)\}/, (_, code) => String.fromCodePoint(parseInt(code, 16)))
        .replace(/^\\(.)$/, "$1"),
    );
    if (letters.length === 0) throw new Error(`${path}: ${list} draws no letter`);
    return letters.join("");
  });
  return drawn;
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
