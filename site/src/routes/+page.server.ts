import cargoToml from "../../../Cargo.toml?raw";
import galleryToml from "../../../gallery/Cargo.toml?raw";
import galleryLib from "../../../gallery/src/lib.rs?raw";
import galleryMain from "../../../gallery/src/main.rs?raw";
import galleryView from "../../../gallery/src/gallery.rs?raw";
import assetsRs from "../../../src/assets.rs?raw";
import themeRs from "../../../src/theme.rs?raw";
import lineCss from "../../../web/line.css?raw";
import themeCss from "../../../web/theme.css?raw";
import pageCss from "./layout.css?raw";
import {
  crateVersion,
  glyphs,
  linesStarting,
  pairings,
  palette,
  ramps,
  rustItem,
} from "#lib/source.ts";
import type { PageServerLoad } from "./$types";

const icons = import.meta.glob<string>("../../../assets/icons/*.svg", {
  query: "?raw",
  import: "default",
  eager: true,
});

export const load: PageServerLoad = () => {
  const version = crateVersion(cargoToml);
  const lib = (head: string) => rustItem(galleryLib, head, "gallery/src/lib.rs");
  return {
    version,
    palettes: { light: palette(themeRs, "light"), dark: palette(themeRs, "dark") },
    ramps: ramps(themeCss),
    pairings: pairings(lineCss),
    glyphs: glyphs(
      assetsRs,
      Object.fromEntries(Object.entries(icons).map(([path, svg]) => [path.split("/").pop(), svg])),
    ),
    code: {
      dependencies: [
        "[dependencies]",
        ...linesStarting(galleryToml, ["gpui = ", "gpui_platform = "], "gallery/Cargo.toml"),
        `saseon = { git = "https://github.com/bunny-holes/saseon", tag = "v${version}" }`,
      ].join("\n"),
      run: [lib("fn run("), lib("fn start(")].join("\n\n"),
      main: rustItem(galleryMain, "fn main(", "gallery/src/main.rs"),
      look: [
        lib("fn follow_appearance("),
        lib("fn take_look("),
        lib("fn appearance("),
        lib("fn theme_for("),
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
