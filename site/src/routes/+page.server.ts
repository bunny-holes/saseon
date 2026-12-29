import galleryLib from "../../../gallery/src/lib.rs?raw";
import galleryMain from "../../../gallery/src/main.rs?raw";
import galleryView from "../../../gallery/src/gallery.rs?raw";
import dotsRs from "../../../src/board/dots.rs?raw";
import dotsSnap from "../../../src/board/snapshots/saseon__board__dots__tests__dots.snap?raw";
import formRs from "../../../src/theme/form.rs?raw";
import iconRs from "../../../assets/src/icon.rs?raw";
import schemeRs from "../../../src/theme/scheme.rs?raw";
import stepRs from "../../../src/theme/step.rs?raw";
import themeRs from "../../../src/theme/appearance.rs?raw";
import tokenRs from "../../../src/theme/token.rs?raw";
import drawingRs from "../../../xtask/src/lettering/drawing.rs?raw";
import lineCss from "../../../web/line.css?raw";
import pageCss from "./layout.css?raw";
import { dependencies, version } from "#lib/install.ts";
import {
  dotScreens,
  formSteps,
  glyphs,
  lettering,
  linesStarting,
  pairings,
  rustItem,
  rustItemHolding,
  rustNumber,
  schemes,
  textSteps,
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
    schemes: schemes(schemeRs, byFileName(schemeFiles)),
    pairings: pairings(lineCss),
    tokens: themePairs(tokenRs),
    type: { steps: textSteps(stepRs), lettering: lettering(drawingRs) },
    form: {
      cuts: formSteps(formRs, "Chamfer", "px"),
      lifts: formSteps(formRs, "Lift", "px"),
      strokes: formSteps(formRs, "Stroke", "px"),
      paces: formSteps(formRs, "Pace", "ms"),
    },
    dots: {
      screens: dotScreens(dotsSnap),
      sizes: formSteps(formRs, "Dot", "share"),
      swell: rustNumber(dotsRs, "SWELL", "src/board/dots.rs"),
    },
    glyphs: glyphs(iconRs, byFileName(icons)),
    code: {
      dependencies,
      run: [lib("fn run("), lib("fn launch("), lib("fn start(")].join("\n\n"),
      main: rustItem(galleryMain, "fn main(", "gallery/src/main.rs"),
      look: [
        rustItem(themeRs, "fn set_theme(", "src/theme/appearance.rs"),
        rustItemHolding(themeRs, "impl Theme {", "pub fn change(", "src/theme/appearance.rs"),
        lib("struct Launch {"),
        lib("impl Launch {"),
        lib("fn mode_named("),
        lib("fn scheme_named("),
        lib("fn follow_status_bar("),
      ].join("\n\n"),
      card: rustItem(galleryView, "fn card(", "gallery/src/gallery.rs"),
      controls: rustItem(galleryView, "fn controls(", "gallery/src/gallery.rs"),
      webInstall: "npm i -D saseon",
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
