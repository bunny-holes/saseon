// Check the static site: its pages, not the draft and the gallery the build puts beside them.
import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { parseHTML } from "linkedom";
import en from "../messages/en.json" with { type: "json" };
import ko from "../messages/ko.json" with { type: "json" };

// Paraglide falls back to the base locale. A missing translation must fail the build.
const keys = new Set([...Object.keys(en), ...Object.keys(ko)]);
keys.delete("$schema");
for (const [locale, messages] of Object.entries({ en, ko })) {
  for (const key of keys) {
    assert.ok(messages[key]?.trim(), `messages/${locale}.json is missing ${key}`);
  }
}
console.log(`${keys.size} messages in both English and Korean`);

const pages = new Set(
  globSync("**/*.html", { cwd: "build", exclude: ["draft/**", "gallery/**"] }).map((file) =>
    ("/" + file.replaceAll("\\", "/")).replace(/\/index\.html$/, "/"),
  ),
);
assert.ok(pages.has("/"), "Missing homepage");
for (const path of pages) {
  const locale = path.startsWith("/ko/") ? "ko" : "en";
  const other = locale === "ko" ? "en" : "ko";
  const base = path.replace(/^\/ko\//, "/");
  const paths = { en: base, ko: "/ko" + base, "x-default": base };
  assert.ok(pages.has(paths[other]), `Missing ${paths[other]}`);
  const { document } = parseHTML(readFileSync(`build${path}index.html`, "utf8"));

  assert.equal(document.documentElement.lang, locale, path);
  assert.ok(!document.querySelector("script"), `${path} sends a script`);
  const alternates = document.head.querySelectorAll('link[rel="alternate"][hreflang]');
  assert.equal(alternates.length, 3, path);
  for (const [lang, href] of Object.entries(paths)) {
    const link = alternates.find((item) => item.getAttribute("hreflang") === lang);
    assert.equal(
      link?.getAttribute("href"),
      "https://saseon.xiyo.dev" + href,
      `${path} hreflang=${lang}`,
    );
  }

  const switcher = document.querySelector(`header a[lang="${other}"][hreflang="${other}"]`);
  assert.equal(switcher?.getAttribute("href"), paths[other], `${path} language link`);
  assert.equal(switcher.textContent.trim(), other === "en" ? en.language : ko.language, path);

  if (locale === "en") {
    for (const element of document.body.querySelectorAll('[lang="ko"]')) element.remove();
    assert.doesNotMatch(document.body.textContent, /\p{Script=Hangul}/u, path);
    for (const element of document.body.querySelectorAll("[alt], [title], [aria-label]")) {
      for (const name of ["alt", "title", "aria-label"]) {
        assert.doesNotMatch(element.getAttribute(name) ?? "", /\p{Script=Hangul}/u, path);
      }
    }
  } else {
    assert.match(document.body.textContent, /\p{Script=Hangul}/u, path);
  }
  console.log(`${path} (${locale}) has its language link, alternates and no script`);
}
