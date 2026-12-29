// Paraglide falls back to the base locale, so a word missing in one language would pass the build unseen.
import { expect, it } from "vite-plus/test";
import en from "../../messages/en.json" with { type: "json" };
import ko from "../../messages/ko.json" with { type: "json" };
import { missingRustTerms, publicRustNames } from "./rust-terms.ts";

const rust = import.meta.glob<string>("../../../src/**/*.rs", {
  query: "?raw",
  import: "default",
  eager: true,
});
/** The crates of saseon's whose items it gives an app under its own name. */
const crates = import.meta.glob<string>("../../../{assets,core,kit}/src/**/*.rs", {
  query: "?raw",
  import: "default",
  eager: true,
});

it("has every message in both English and Korean", () => {
  const keys = new Set([...Object.keys(en), ...Object.keys(ko)]);
  keys.delete("$schema");
  const missing = Object.entries({ en, ko } as Record<string, Record<string, string>>).flatMap(
    ([locale, messages]) =>
      [...keys].filter((key) => !messages[key]?.trim()).map((key) => `${locale}: ${key}`),
  );
  expect(missing).toEqual([]);
});

it("names only public saseon Rust items in either language", () => {
  const isPublic = publicRustNames(
    Object.fromEntries([
      ...Object.entries(rust).map(([path, text]) => [path.slice("../../../src/".length), text]),
      ...Object.entries(crates).map(([path, text]) => [
        path.slice("../../../".length).replace(/^(\w+)\/src\//, "saseon_$1/"),
        text,
      ]),
    ]),
  );
  expect(missingRustTerms({ en, ko }, isPublic)).toEqual([]);
});

it("reports the language, key and name of stale or private Rust terms", () => {
  const isPublic = publicRustNames({
    "lib.rs": `pub mod label;
pub mod theme;
mod hidden;
pub use hidden::{View, Other as Alias};
pub use gpui_base::Disableable;
pub use saseon_assets::IconName;
`,
    "saseon_assets/lib.rs": `mod icon;
pub use crate::icon::IconName;
`,
    "saseon_assets/icon.rs": `pub enum IconName {}`,
    "theme.rs": `mod appearance;
pub use appearance::Theme;
`,
    "theme/appearance.rs": `pub struct Theme;
impl Theme {
    pub fn change() {}
    pub(crate) fn held() {}
}
`,
    "label.rs": `pub struct Label;
impl Label {
    pub fn micro() {}
    pub(crate) fn internal() {}
}
`,
    "hidden.rs": `pub struct View;
pub struct Other;
impl Other {
    pub const fn new() {}
}
`,
  });
  const terms = (...names: string[]) => names.map((name) => `{#term}${name}{/term}`).join(" ");
  expect(
    missingRustTerms(
      {
        en: {
          api: terms("saseon::label::Label::micro", "Alias::new", "View", "Disableable"),
          crates: terms("theme::Theme", "theme::Theme::change", "IconName"),
          other: terms("Cargo.toml", "src/theme.rs", "bg-panel", "cargo xtask check", "None"),
        },
        ko: {
          api: terms(
            "Removed",
            "label::Label::internal",
            "label::Label::gone",
            "hidden::View",
            "Label::micro",
            "theme::Theme::held",
            "Disableable::disabled",
          ),
        },
      },
      isPublic,
    ),
  ).toEqual([
    "ko: api: Removed",
    "ko: api: label::Label::internal",
    "ko: api: label::Label::gone",
    "ko: api: hidden::View",
    "ko: api: Label::micro",
    "ko: api: theme::Theme::held",
    "ko: api: Disableable::disabled",
  ]);
});
