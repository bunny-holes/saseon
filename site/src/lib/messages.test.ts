// Paraglide falls back to the base locale, so a word missing in one language would pass the build unseen.
import { expect, it } from "vite-plus/test";
import en from "../../messages/en.json" with { type: "json" };
import ko from "../../messages/ko.json" with { type: "json" };

it("has every message in both English and Korean", () => {
  const keys = new Set([...Object.keys(en), ...Object.keys(ko)]);
  keys.delete("$schema");
  const missing = Object.entries({ en, ko } as Record<string, Record<string, string>>).flatMap(
    ([locale, messages]) =>
      [...keys].filter((key) => !messages[key]?.trim()).map((key) => `${locale}: ${key}`),
  );
  expect(missing).toEqual([]);
});
