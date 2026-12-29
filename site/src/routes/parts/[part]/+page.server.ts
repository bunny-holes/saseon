import { error } from "@sveltejs/kit";
import groupsRs from "../../../../../gallery/src/groups.rs?raw";
import partsRs from "../../../../../gallery/src/parts.rs?raw";
import { dependencies } from "#lib/install.ts";
import { partGroups, partNamed, partNames } from "#lib/parts.ts";
import { api, contrast, examples, keys, names, tokens } from "#lib/rust.ts";
import type { EntryGenerator, PageServerLoad } from "./$types";

/** Files read with import.meta.glob, by their path from the repository's root. */
function fromRoot(files: Record<string, string>): Record<string, string> {
  return Object.fromEntries(
    Object.entries(files).map(([path, text]) => [path.replace(/^(\.\.\/)+/, ""), text]),
  );
}

const galleryParts = fromRoot(
  import.meta.glob<string>("../../../../../gallery/src/parts/*.rs", {
    query: "?raw",
    import: "default",
    eager: true,
  }),
);
const saseon = fromRoot(
  import.meta.glob<string>(
    [
      "../../../../../src/*.rs",
      "../../../../../src/*/*.rs",
      "../../../../../kit/src/*.rs",
      "../../../../../kit/src/*/*.rs",
      "../../../../../core/src/*.rs",
      "../../../../../assets/src/*.rs",
      "../../../../../theme/src/theme.rs",
    ],
    {
      query: "?raw",
      import: "default",
      eager: true,
    },
  ),
);
const snapshots = fromRoot(
  import.meta.glob<string>(
    "../../../../../gallery/src/snapshots/saseon_gallery__parts__tests__*.snap",
    { query: "?raw", import: "default", eager: true },
  ),
);
const contrastTables = fromRoot(
  import.meta.glob<string>("../../../../../src/snapshots/saseon__theme__tests__contrast_*.snap", {
    query: "?raw",
    import: "default",
    eager: true,
  }),
);

/** A file of the repository, by its path from the root; one that is not there stops the build. */
function file(files: Record<string, string>, path: string): string {
  const text = files[path];
  if (text === undefined) throw new Error(`${path} is not there`);
  return text;
}

/** A snapshot's text, under insta's header. */
function snapshot(name: string): string {
  const text = file(snapshots, `gallery/src/snapshots/saseon_gallery__parts__tests__${name}.snap`);
  return text.slice(text.indexOf("---", 3) + 3).trim();
}

/** How tall a scene is drawn, by its lowest box, with the frame's room under it. */
function height(scene: string): number {
  let bottom = 0;
  for (const line of scene.split("\n")) {
    const box = /^\w+\s+#\w+\s+([\d.]+),([\d.]+) ([\d.]+)x([\d.]+)/.exec(line);
    if (!box) continue;
    const [, , y, width, tall] = box.map(Number);
    if (y === 0 && width >= 700) continue;
    bottom = Math.max(bottom, y + tall);
  }
  return Math.ceil(bottom + 24);
}

const groups = partGroups(groupsRs, partsRs);

export const entries: EntryGenerator = () => partNames(partsRs).map((part) => ({ part }));

export const load: PageServerLoad = ({ params }) => {
  const part = partNamed(params.part);
  if (!part) error(404);
  const path = `gallery/src/parts/${part.name.replaceAll("-", "_")}.rs`;
  const partRs = file(galleryParts, path);
  const sources = [...new Set([...part.types.map((type) => type.file), ...(part.draws ?? [])])];
  const drawn = tokens(
    sources.map((source) => file(saseon, source)),
    file(saseon, "theme/src/theme.rs"),
  );
  const tables = Object.fromEntries(
    Object.entries(contrastTables).map(([path, table]) => {
      const [, scheme, look] = /contrast_(\w+)_(\w+)\.snap$/.exec(path)!;
      return [`${scheme} ${look}`, table];
    }),
  );
  const pairs = contrast(tables, [...drawn, ...(part.on ?? [])]);
  return {
    name: part.name,
    groups,
    path,
    dependencies,
    examples: examples(partRs, path).map((example) => ({
      ...example,
      tree: snapshot(`structure_${part.name}_${example.name}`),
      height: Math.max(height(snapshot(`scene_${part.name}_${example.name}`)), part.room ?? 0),
    })),
    keys: keys(partRs, path),
    api: part.types
      .filter(({ table }) => table !== false)
      .map(({ type, file: source }) => api(file(saseon, source), type, source)),
    tokens: drawn.filter((token) =>
      pairs.some(({ pair }) =>
        pair
          .split(/ (?:at \d+% )?on /)
          .map((name) => name.replace(/^the /, ""))
          .some((name) => names(name, token)),
      ),
    ),
    contrast: pairs,
    looks: Object.keys(tables).sort((a, b) => order(a) - order(b) || a.localeCompare(b)),
  };
};

/** The schemes in the order of `Scheme::ALL`; light before dark. */
function order(look: string): number {
  const [scheme, mode] = look.split(" ");
  return (
    ["saseon", "jikseon", "gokseon", "neungseon", "silseon", "gwangseon"].indexOf(scheme) * 2 +
    (mode === "dark" ? 1 : 0)
  );
}
