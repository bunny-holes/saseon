import { associatedFunctions } from "./rust.ts";

interface Module {
  modules: Map<string, { path: string; public: boolean }>;
  items: Set<string>;
  functions: Set<string>;
  exports: Map<string, string[]>;
}

/**
 * Checks paths against the crate's rustfmt-formatted module files. The files of saseon's other crates
 * come beside them, each under its crate's name (`saseon_assets/lib.rs`), and a re-export is followed
 * into them. Explicit re-exports of any other dependency supply their exported name, not their
 * members. This is a source check, not cfg or macro expansion.
 */
export function publicRustNames(files: Record<string, string>): (name: string) => boolean {
  const modules = new Map<string, Module>();
  const crates = Object.keys(files).flatMap(
    (path) => /^(saseon_\w+)\/lib\.rs$/.exec(path)?.[1] ?? [],
  );
  /** The root of the crate that the module at `path` is in. */
  const root = (path: string) =>
    crates.find((name) => path === name || path.startsWith(`${name}/`)) ?? "";
  function read(path: string, source: string) {
    const module: Module = {
      modules: new Map(),
      items: new Set(),
      functions: new Set(associatedFunctions(source)),
      exports: new Map(),
    };
    modules.set(path, module);
    for (const [, visibility, name] of source.matchAll(/^(pub(?:\([^)]*\))? )?mod (\w+);/gm)) {
      const child = path ? `${path}/${name}` : name;
      const text = files[`${child}.rs`] ?? files[`${child}/mod.rs`];
      if (text === undefined) continue;
      module.modules.set(name, { path: child, public: visibility === "pub " });
      read(child, text);
    }
    for (const [, name] of source.matchAll(
      /^pub (?:(?:async |const |unsafe )*fn|struct|enum|trait|type|const|static) (\w+)/gm,
    )) {
      module.items.add(name);
    }
    for (const [, tree] of source.matchAll(/^pub use ([^;]+);/gm)) {
      const group = /^(.*::)\{([^{}]*)\}$/.exec(tree);
      const leaves = group
        ? group[2]
            .split(",")
            .filter((leaf) => leaf.trim())
            .map((leaf) => group[1] + leaf.trim())
        : [tree];
      for (const leaf of leaves) {
        const alias = /^([\w:]+)(?: as (\w+))?$/.exec(leaf);
        if (!alias) continue; // A glob does not explicitly name an export.
        const target = alias[1].split("::");
        const last = target.at(-1);
        if (last) module.exports.set(alias[2] ?? last, target);
      }
    }
  }
  read("", files["lib.rs"]);
  for (const name of crates) read(name, files[`${name}/lib.rs`]);

  function resolves(
    path: string,
    [head, ...tail]: string[],
    seen: Set<string>,
    inside = false,
  ): boolean {
    const module = modules.get(path);
    if (!module || !head) return false;
    const child = module.modules.get(head);
    if (child && (inside || child.public)) {
      return tail.length === 0 || resolves(child.path, tail, seen);
    }
    if (module.items.has(head)) {
      return tail.length === 0 || module.functions.has([head, ...tail].join("::"));
    }
    const target = module.exports.get(head);
    const key = `${path}:${head}`;
    if (!target || seen.has(key)) return false;
    seen.add(key);
    const [first, ...rest] = target;
    if (first === "crate") return resolves(root(path), [...rest, ...tail], seen, true);
    if (first === "self") return resolves(path, [...rest, ...tail], seen, true);
    if (first === "super")
      return resolves(path.split("/").slice(0, -1).join("/"), [...rest, ...tail], seen, true);
    if (module.modules.has(first) || module.items.has(first) || module.exports.has(first))
      return resolves(path, [...target, ...tail], seen, true);
    if (crates.includes(first)) return resolves(first, [...rest, ...tail], seen);
    return target.length > 1 && tail.length === 0;
  }

  return (name) => resolves("", name.replace(/^saseon::/, "").split("::"), new Set());
}

// These code labels name Rust's Option variant, GPUI's plist value, and gallery environment
// variables, respectively. None is advertised as an item in saseon's API.
const nonApiTerms = new Set(["None", "GPUIIosSceneDelegate", "SASEON_APPEARANCE", "SASEON_SCHEME"]);

export function missingRustTerms(
  messages: Record<string, Record<string, string>>,
  isPublic: (name: string) => boolean,
): string[] {
  return Object.entries(messages).flatMap(([locale, catalog]) =>
    Object.entries(catalog).flatMap(([key, text]) =>
      [...text.matchAll(/\{#term\}([\s\S]*?)\{\/term\}/g)]
        .map(([, term]) => term.trim())
        .filter((term) => /^(?:[A-Z]\w*|\w+(?:::\w+)+)$/.test(term))
        .filter((term) => !nonApiTerms.has(term) && !isPublic(term))
        .map((term) => `${locale}: ${key}: ${term}`),
    ),
  );
}
