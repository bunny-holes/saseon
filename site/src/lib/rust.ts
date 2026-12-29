// Reads a part's page out of the Rust when the site is built: its examples and the keys its tests press from the
// gallery, its builders, defaults and traits and the tokens it draws with from saseon, and the contrast of those tokens
// from the theme's snapshots. A name it looks for and does not find stops the build.

import { rustItem } from "./source.ts";

/** The items of `const NAME: [...] = [ ... ];` in `source`, as written between its brackets. */
function constant(source: string, name: string, path: string): string {
  const found = new RegExp(`const ${name}: [^=]+=\\s*\\[([^]*?)\\];`).exec(source);
  if (!found) throw new Error(`${path}: no const ${name}`);
  return found[1];
}

/** One example of a part: its name and the function of the gallery that draws it, as it is written. */
export interface Example {
  name: string;
  code: string;
}

/**
 * A part's examples in the order of `EXAMPLES` in `gallery/src/parts/<part>.rs`, each with the function its `draw`
 * calls for it (the arm `"checked" => checked(…)`, or the last arm `_ => checkbox(…)` for the first example; a part
 * with one example has no match, and its `draw` calls its function alone). A part whose `draw` draws every example
 * itself, from what its `prepare` made, shows those two.
 */
export function examples(partRs: string, path: string): Example[] {
  const names = [...constant(partRs, "EXAMPLES", path).matchAll(/"([\w-]+)"/g)].map(
    ([, name]) => name,
  );
  if (!names.length) throw new Error(`${path}: EXAMPLES has no examples`);
  const draw = rustItem(partRs, "fn draw(", path);
  const whole = [
    ...(partRs.includes("fn prepare(") ? [rustItem(partRs, "fn prepare(", path)] : []),
    draw,
  ].join("\n\n");
  const drawn = (name: string) =>
    new RegExp(`^(?:pub(?:\\(super\\))? )?fn ${name}\\(`, "m").test(partRs);
  return names.map((name, index) => {
    const arm =
      new RegExp(`"${name}" => (\\w+)\\(`).exec(draw) ??
      (index === 0
        ? (/_ => (\w+)\(/.exec(draw) ?? /^ {4}(\w+)\(.*\)\.into_any_element\(\)$/m.exec(draw))
        : null);
    if (!arm || !drawn(arm[1])) return { name, code: whole };
    return { name, code: rustItem(partRs, `fn ${arm[1]}(`, path) };
  });
}

/** A key a part's tests press, and what it does by the name of its words (`key_toggle`). */
export interface Key {
  keys: string;
  does: string;
}

/** The keys of `KEYS` in `gallery/src/parts/<part>.rs`; none for a part that takes no focus, as its tests show. */
export function keys(partRs: string, path: string): Key[] {
  const found = [...constant(partRs, "KEYS", path).matchAll(/\("([^"]+)", "(\w+)"\)/g)];
  return found.map(([, keys, does]) => ({
    keys,
    does,
  }));
}

/** A builder of a type, or a method a trait gives it. */
export interface Builder {
  name: string;
  /** Its arguments, as written: `checked: bool`. */
  takes: string;
  /** The first sentence of its doc comment. */
  doc: string;
  /** What `new` sets the field it writes to, as written; none when it writes no field `new` sets. */
  default?: string;
  /** The trait it comes with, if it is a trait's. */
  trait?: string;
}

/** A type of a part: how it is made, its builders and the traits it has. */
export interface Api {
  type: string;
  path: string;
  /** `new`'s arguments, as written; none for a type not made by `new`, as an enum is. */
  made?: string;
  builders: Builder[];
  traits: string[];
}

/** The lines of each block of `source` that opens with a line matching `head` at the first column, to its `}`. */
function blocks(source: string, head: RegExp): { head: string; lines: string[] }[] {
  const lines = source.split("\n");
  const found = [];
  for (let start = 0; start < lines.length; start += 1) {
    if (!head.test(lines[start])) continue;
    // `impl StatefulInteractiveElement for Surface {}` has no body.
    const end = lines[start].endsWith("{}")
      ? start + 1
      : lines.findIndex((line, index) => index > start && line === "}");
    found.push({ head: lines[start], lines: lines.slice(start + 1, end) });
  }
  return found;
}

/** The functions of a block: name, arguments, doc, body; `pub` ones only in an inherent impl. */
function functions(lines: string[], publicOnly: boolean) {
  const found = [];
  for (let at = 0; at < lines.length; at += 1) {
    const match = /^ {4}(pub )?(?:(?:const|async|unsafe) )*fn (\w+)(<[^(]*>)?\(/.exec(lines[at]);
    if (!match || (publicOnly && !match[1])) continue;
    let signature = lines[at];
    let end = at;
    // A signature ends at its body's brace, at a `;`, or at a body written on its line (`fn close(&mut self) {}`).
    while (!/[{;}]\s*$/.test(lines[end])) signature += " " + lines[++end].trim();
    const body = [];
    if (signature.trimEnd().endsWith("{")) {
      for (let line = end + 1; line < lines.length && lines[line] !== "    }"; line += 1)
        body.push(lines[line]);
    }
    const doc = [];
    for (let line = at - 1; line >= 0 && /^ {4}(\/\/\/|#\[)/.test(lines[line]); line -= 1) {
      if (lines[line].trimStart().startsWith("///"))
        doc.unshift(lines[line].trim().replace(/^\/\/\/ ?/, ""));
    }
    const takes = signature
      .slice(signature.indexOf("(") + 1, signature.lastIndexOf(")"))
      .replace(/^\s*&?(mut )?self\b,?\s*/, "")
      .replace(/,\s*$/, "")
      .trim();
    found.push({ name: match[2], takes, doc: firstSentence(doc), body: body.join("\n") });
  }
  return found;
}

/** The inherent public functions and public trait functions declared in a module. */
export function associatedFunctions(source: string): string[] {
  const inherent = /^impl(?:<[^>]*>)? (\w+)(?:<[^>]*>)?(?: \{| where\b|$)/;
  const trait = /^pub trait (\w+)(?:[ <:{]|$)/;
  return [
    ...blocks(source, inherent).flatMap(({ head, lines }) =>
      functions(lines, true).map(({ name }) => `${inherent.exec(head)?.[1]}::${name}`),
    ),
    ...blocks(source, trait).flatMap(({ head, lines }) =>
      functions(lines, false).map(({ name }) => `${trait.exec(head)?.[1]}::${name}`),
    ),
  ];
}

/** The first sentence of a doc comment, its links read as their words. */
function firstSentence(doc: string[]): string {
  const text = doc
    .join(" ")
    .split(/ {2}|\n\n/)[0]
    .replace(/\[`?([^\]`]+)`?\]\([^)]*\)/g, "$1")
    .replace(/\[`([^`]+)`\]/g, "$1");
  const end = /\.(\s|$)/.exec(text);
  return end ? text.slice(0, end.index + 1) : text;
}

/** What `new` sets `field` to, as written, or whether it is the argument of `new`. */
function initial(made: string, field: string): string | undefined {
  const set = new RegExp(`^\\s*${field}(: (.+?))?,\\s*$`, "m").exec(made);
  if (!set) return undefined;
  return set[2] ?? field;
}

/** The type `type` of `source` (saseon's `src/<module>.rs`), read as the page's API table shows it. */
export function api(source: string, type: string, path: string): Api {
  // A trait of saseon's (`ScrollableElement`) is read as its methods; a type, as its own impl's.
  const declaredHere = blocks(source, new RegExp(`^pub trait ${type}\\b`));
  const inherent =
    declaredHere.length > 0
      ? declaredHere
      : blocks(source, new RegExp(`^impl(<[^>]*>)? ${type}(<[^>]*>)?( \\{|$)`));
  if (inherent.length === 0) throw new Error(`${path}: no impl ${type}`);
  const own = inherent.flatMap((block) => functions(block.lines, declaredHere.length === 0));
  const made = own.find((fn) => fn.name === "new");
  const defaultOf = (body: string) => {
    const written = /self\.(\w+) = /.exec(body);
    return written && made ? initial(made.body, written[1]) : undefined;
  };
  const builders: Builder[] = own
    .filter((fn) => fn.name !== "new")
    .map((fn) => ({ name: fn.name, takes: fn.takes, doc: fn.doc, default: defaultOf(fn.body) }));
  const traits: string[] = [];
  for (const block of blocks(
    source,
    new RegExp(`^impl(<[^>]*>)? ([\\w:]+(<[^>]*>)?) for ${type}(<[^>]*>)? \\{`),
  )) {
    const name = /impl(?:<[^>]*>)? (?:[\w]+::)*(\w+(?:<[^>]*>)?) for/.exec(block.head)![1];
    if (name === "RenderOnce") continue;
    traits.push(name);
    const declared = blocks(source, new RegExp(`^pub trait ${name.replace(/<.*/, "")}\\b`))[0];
    for (const fn of functions(block.lines, false)) {
      if (fn.name.startsWith("is_") || fn.name === "from") continue;
      const doc = declared
        ? functions(declared.lines, false).find((own) => own.name === fn.name)?.doc
        : undefined;
      builders.push({
        name: fn.name,
        takes: fn.takes,
        doc: doc ?? "",
        default: defaultOf(fn.body),
        trait: name,
      });
    }
    // What the trait gives besides: its provided methods, declared in the same file (`ButtonVariants::primary`).
    if (declared) {
      for (const fn of functions(declared.lines, false)) {
        if (builders.some((builder) => builder.name === fn.name)) continue;
        builders.push({ name: fn.name, takes: fn.takes, doc: fn.doc, trait: name });
      }
    }
  }
  return { type, path, made: made?.takes, builders, traits };
}

/**
 * What each case of a theme's enum names, read from the arms of its function in `src/theme/appearance.rs`: `Tone::Ink =>
 * self.ink()` in `fn tone`, `Fill::Plate => (self.plate(), self.onplate())` in `fn fill`. `Self::ON_VEIL` is
 * `on_veil`.
 */
function arms(themeRs: string, enumName: string, fnHead: string): Map<string, string[]> {
  const body = rustItemIn(themeRs, fnHead);
  const named = new Map<string, string[]>();
  for (const [, name, colours] of body.matchAll(
    new RegExp(`${enumName}::(\\w+) => (.+?),?$`, "gm"),
  )) {
    named.set(
      name,
      [...colours.matchAll(/(?:self\.(\w+)\(\)|Self::(\w+))/g)].map(
        ([, field, constant]) => field ?? constant.toLowerCase(),
      ),
    );
  }
  if (!named.size) throw new Error(`src/theme/appearance.rs: no ${enumName} arms in ${fnHead}`);
  return named;
}

/** The function of `impl Theme` whose line starts with `head`, down to its closing brace at its indent. */
function rustItemIn(source: string, head: string): string {
  const start = source.indexOf(head);
  if (start < 0) throw new Error(`src/theme/appearance.rs: no ${head}`);
  const end = source.indexOf("\n    }\n", start);
  return source.slice(start, end);
}

/**
 * The tokens `sources` draw with, in the order first written: `theme.<token>` and `cx.theme().<token>`, and the
 * colours a `Tone::<case>` or a `Fill::<case>` names in `src/theme/appearance.rs` (`themeRs`).
 */
export function tokens(sources: string[], themeRs: string): string[] {
  const tones = arms(themeRs, "Tone", "const fn tone(");
  const fills = arms(themeRs, "Fill", "const fn fill(");
  const found = new Set<string>();
  for (const source of sources) {
    for (const [, token] of source.matchAll(/theme(?:\(\))?\.(\w+)\b(?!\()/g)) found.add(token);
    for (const [, kind, name] of source.matchAll(/\b(Tone|Fill)::(\w+)/g)) {
      const colours = (kind === "Tone" ? tones : fills).get(name);
      if (!colours) throw new Error(`src/theme/appearance.rs: no ${kind}::${name}`);
      for (const colour of colours) found.add(colour);
    }
    // A colour the theme works out, by the name its contrast snapshots give it.
    for (const [, step] of source.matchAll(/theme\.danger\(Danger::(\w+)\)/g)) {
      found.add(
        step === "Tone"
          ? "danger tone"
          : step === "Fill"
            ? "danger fill"
            : `danger fill ${step.toLowerCase()}`,
      );
    }
    for (const [, token] of source.matchAll(/theme\.hover\(theme\.(\w+)\)/g))
      found.add(`${token} lightened`);
  }
  return [...found];
}

/** Whether a colour as a contrast row names it is `token`: the veil is named over what it covers, "veil over white". */
export function names(name: string, token: string): boolean {
  return name === token || name.startsWith(`${token} over `);
}

/** A pair of tokens a part draws, and its contrast in each scheme and look, from the theme's snapshots. */
export interface Contrast {
  pair: string;
  need: string;
  /** By `scheme look` (`saseon light`): the ratio, and whether it meets what it needs. */
  ratios: Record<string, { ratio: string; ok: boolean }>;
}

/**
 * The rows of the theme's contrast snapshots (`src/snapshots/saseon__theme__tests__contrast_<scheme>_<look>.snap`, by
 * `scheme look`) whose text and ground are both among `tokens`.
 */
export function contrast(tables: Record<string, string>, tokens: string[]): Contrast[] {
  const rows = new Map<string, Contrast>();
  for (const [look, table] of Object.entries(tables)) {
    for (const line of table.split("\n")) {
      const row =
        /^(?:the )?([\w ]+?)(?: at \d+%)? on (?:the )?([\w ]+?): .*?#\w+\s+on #\w+\s+([\d.]+)\s+(\w+ >= [\d.]+)\s+(ok|UNDER)/.exec(
          line,
        );
      if (!row) continue;
      const [, fore, back, ratio, need, verdict] = row;
      if (
        !tokens.some((token) => names(fore, token)) ||
        !tokens.some((token) => names(back, token))
      )
        continue;
      const pair = line.slice(0, line.indexOf(":"));
      const entry = rows.get(pair) ?? { pair, need, ratios: {} };
      entry.ratios[look] = { ratio, ok: verdict === "ok" };
      rows.set(pair, entry);
    }
  }
  return [...rows.values()];
}
