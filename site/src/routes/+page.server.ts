import galleryLib from "../../../gallery/src/lib.rs?raw";
import galleryMain from "../../../gallery/src/main.rs?raw";
import galleryView from "../../../gallery/src/gallery.rs?raw";
import iconRs from "../../../src/icon.rs?raw";
import themeRs from "../../../src/theme.rs?raw";
import lineCss from "../../../web/line.css?raw";
import pageCss from "./layout.css?raw";
import { dependencies, version } from "#lib/install.ts";
import {
  glyphs,
  linesStarting,
  pairings,
  rustItem,
  rustItemHolding,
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
  const lib = (head: string) => rustItem(galleryLib, head, "gallery/src/lib.rs");
  return {
    version,
    schemes: schemes(themeRs, byFileName(schemeFiles)),
    pairings: pairings(lineCss),
    tokens: themePairs(themeRs),
    glyphs: glyphs(iconRs, byFileName(icons)),
    code: {
      dependencies,
      run: [lib("fn run("), lib("fn launch("), lib("fn start(")].join("\n\n"),
      main: rustItem(galleryMain, "fn main(", "gallery/src/main.rs"),
      look: [
        rustItem(themeRs, "fn set_theme(", "src/theme.rs"),
        rustItemHolding(themeRs, "impl Theme {", "pub fn change(", "src/theme.rs"),
        lib("struct Launch {"),
        lib("impl Launch {"),
        lib("fn mode_named("),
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
