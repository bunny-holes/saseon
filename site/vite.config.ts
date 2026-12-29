import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, rmSync } from "node:fs";
import { resolve } from "node:path";
import { defineConfig, lazyPlugins, type Plugin } from "vite-plus";
import { paraglideVitePlugin } from "@inlang/paraglide-js";
import tailwindcss from "@tailwindcss/vite";
import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";

/** What the build puts beside the page, in `static/`: Burrow's draft and the gallery's web build. */
const besideThePage = ["/draft/", "/gallery/"];

/**
 * Builds what goes beside the page into `static/` once, before the page: the gallery for the browser (`cargo xtask
 * web`, a release build of the wasm module and wasm-bindgen's JavaScript) at `/gallery/`, and Burrow's draft at
 * `/draft/`, from its `design/` folder beside this repository or at `BURROW_DESIGN`. `SASEON_SITE_ONLY` leaves them
 * out, as `cargo xtask verify` does: the page alone.
 */
function beside(): Plugin {
  let built = false;
  return {
    name: "saseon:beside",
    apply: "build",
    buildStart() {
      if (built || process.env.SASEON_SITE_ONLY) return;
      built = true;
      execFileSync("cargo", ["xtask", "web", "--out", "site/static/gallery"], {
        cwd: "..",
        stdio: "inherit",
      });
      const design = resolve(process.env.BURROW_DESIGN ?? "../../burrow/design");
      if (!existsSync(design)) {
        throw new Error(
          `Burrow's design folder is not at ${design}: check it out there or set BURROW_DESIGN`,
        );
      }
      execFileSync("vp", ["run", "build"], { cwd: design, stdio: "inherit" });
      rmSync("static/draft", { recursive: true, force: true });
      mkdirSync("static/draft");
      copyFileSync(resolve(design, "build/index.html"), "static/draft/index.html");
    },
  };
}

export default defineConfig({
  // `vp test`: the extractor and the words in src/, then the built site in tests/, which `vp build` makes first.
  test: { include: ["src/**/*.test.ts", "tests/**/*.test.ts"] },
  fmt: { ignorePatterns: ["project.inlang/cache/**"] },
  lint: {
    jsPlugins: [{ name: "vite-plus", specifier: "vite-plus/oxlint-plugin" }],
    rules: { "vite-plus/prefer-vite-plus-imports": "error" },
    options: { typeAware: true, typeCheck: true },
  },
  // The page reads the crate's fonts, icons, theme and gallery code from the repository around it.
  server: { fs: { allow: [".."] } },
  plugins: lazyPlugins(() => [
    beside(),
    tailwindcss(),
    sveltekit({
      compilerOptions: {
        // Force runes mode for the project, except for libraries. Can be removed in svelte 6.
        runes: ({ filename }) =>
          filename.split(/[/\\]/).includes("node_modules") ? undefined : true,
      },
      adapter: adapter(),
      prerender: {
        handleHttpError: ({ path, message }) => {
          if (besideThePage.some((place) => path.startsWith(place))) return;
          throw new Error(message);
        },
      },
    }),
    paraglideVitePlugin({
      project: "./project.inlang",
      outdir: "./src/lib/paraglide",
      emitTsDeclarations: true,
      strategy: ["url", "baseLocale"],
      trailingSlash: "always",
    }),
  ]),
});
