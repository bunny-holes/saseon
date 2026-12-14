import cargoToml from "../../../Cargo.toml?raw";
import galleryToml from "../../../gallery/Cargo.toml?raw";
import galleryLib from "../../../gallery/src/lib.rs?raw";
import galleryMain from "../../../gallery/src/main.rs?raw";
import galleryView from "../../../gallery/src/gallery.rs?raw";
import assetsRs from "../../../src/assets.rs?raw";
import themeRs from "../../../src/theme.rs?raw";
import lineCss from "../../../web/line.css?raw";
import pageCss from "./layout.css?raw";
import {
  asApp,
  crateVersion,
  glyphs,
  linesStarting,
  pairings,
  rustItem,
  schemes,
  themePairs,
} from "#lib/source.ts";
import type { PageServerLoad } from "./$types";

const schemeFiles = import.meta.glob<string>("../../../web/themes/*.css", {
  query: "?raw",
  import: "default",
  eager: true,
});

const icons = import.meta.glob<string>("../../../assets/icons/*.svg", {
  query: "?raw",
  import: "default",
  eager: true,
});

export const load: PageServerLoad = () => {
  const version = crateVersion(cargoToml);
  const saseon = `git = "https://github.com/bunny-holes/saseon", tag = "v${version}"`;
  const lib = (head: string) => rustItem(galleryLib, head, "gallery/src/lib.rs");
  return {
    version,
    schemes: schemes(themeRs, byFileName(schemeFiles)),
    pairings: pairings(lineCss),
    tokens: themePairs(themeRs),
    glyphs: glyphs(assetsRs, byFileName(icons)),
    code: {
      dependencies: [
        "[dependencies]",
        ...linesStarting(galleryToml, ["gpui = "], "gallery/Cargo.toml").map((line) =>
          asApp(line, saseon, "gallery/Cargo.toml"),
        ),
        `saseon = { ${saseon} }`,
      ].join("\n"),
      run: [lib("fn run("), lib("fn start(")].join("\n\n"),
      main: rustItem(galleryMain, "fn main(", "gallery/src/main.rs"),
      look: [
        rustItem(themeRs, "fn set_theme(", "src/theme.rs"),
        rustItem(themeRs, "fn follow_look(", "src/theme.rs"),
        rustItem(themeRs, "fn hold_look(", "src/theme.rs"),
        lib("fn held_look("),
        lib("fn scheme("),
        lib("fn scheme_named("),
        lib("fn follow_status_bar("),
      ].join("\n\n"),
      card: rustItem(galleryView, "fn card(", "gallery/src/gallery.rs"),
      controls: rustItem(galleryView, "fn controls(", "gallery/src/gallery.rs"),
      webInstall: `pnpm add -D "saseon@github:bunny-holes/saseon#v${version}&path:/web"`,
      webImports: linesStarting(
        pageCss,
        [
          '@import "tailwindcss"',
          '@import "@skeletonlabs/skeleton"',
          '@import "saseon/theme.css"',
          '@import "saseon/line.css"',
        ],
        "site/src/routes/layout.css",
      ).join("\n"),
    },
  };
};

/** Files read with import.meta.glob, by their file name. */
function byFileName(files: Record<string, string>): Record<string, string> {
  return Object.fromEntries(
    Object.entries(files).map(([path, text]) => [path.split("/").pop(), text]),
  );
}
