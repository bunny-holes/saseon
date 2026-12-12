import { defineConfig, lazyPlugins } from "vite-plus";
import { paraglideVitePlugin } from "@inlang/paraglide-js";
import tailwindcss from "@tailwindcss/vite";
import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";

/** What scripts/site.sh puts beside the page after this build: Burrow's draft and the gallery's web build. */
const besideThePage = ["/draft/", "/gallery/"];

export default defineConfig({
  fmt: {},
  lint: {
    jsPlugins: [{ name: "vite-plus", specifier: "vite-plus/oxlint-plugin" }],
    rules: { "vite-plus/prefer-vite-plus-imports": "error" },
    options: { typeAware: true, typeCheck: true },
  },
  // The page reads the crate's fonts, icons, theme and gallery code from the repository around it.
  server: { fs: { allow: [".."] } },
  plugins: lazyPlugins(() => [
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
