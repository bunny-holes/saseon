// The built site, after `vp build`: each page in both languages, with its language link and alternates and no script,
// and each part's page with its examples and tables filled. The draft and the gallery the build puts beside the pages
// are not the site's own pages.
import { existsSync, globSync, readFileSync } from "node:fs";
import { parseHTML } from "linkedom";
import { describe, expect, it } from "vite-plus/test";
import en from "../messages/en.json" with { type: "json" };
import ko from "../messages/ko.json" with { type: "json" };

if (!existsSync("build/index.html")) {
  throw new Error("No build/index.html: these tests read the built site, so run `vp build` first");
}

/** Every page, by its address. */
const pages = globSync("**/*.html", { cwd: "build", exclude: ["draft/**", "gallery/**"] })
  .map((file) => ("/" + file.replaceAll("\\", "/")).replace(/\/index\.html$/, "/"))
  .sort();

function read(path: string): Document {
  return parseHTML(readFileSync(`build${path}index.html`, "utf8")).document;
}

/** The elements after the heading `id`, up to the next heading of its level. */
function under(document: Document, id: string): Element[] {
  const found: Element[] = [];
  let element = document.getElementById(id)?.nextElementSibling;
  while (element && element.tagName !== "H2") {
    found.push(element);
    element = element.nextElementSibling;
  }
  return found;
}

/** The rows of the tables among `elements`. */
function rows(elements: Element[]): number {
  return elements.reduce(
    (count, element) => count + element.querySelectorAll("tbody tr").length,
    0,
  );
}

it("has a homepage", () => {
  expect(pages).toContain("/");
});

describe.each(pages)("%s", (path) => {
  const locale = path.startsWith("/ko/") ? "ko" : "en";
  const other = locale === "ko" ? "en" : "ko";
  const base = path.replace(/^\/ko\//, "/");
  const paths: Record<string, string> = { en: base, ko: "/ko" + base, "x-default": base };
  const document = read(path);

  it("has its page in the other language", () => {
    expect(pages).toContain(paths[other]);
  });

  it("is in its language and sends no script", () => {
    expect(document.documentElement.lang).toBe(locale);
    expect(document.querySelector("script")).toBeNull();
  });

  it("names both languages and the default as alternates", () => {
    const alternates = [...document.head.querySelectorAll('link[rel="alternate"][hreflang]')];
    expect(
      Object.fromEntries(
        alternates.map((link) => [link.getAttribute("hreflang"), link.getAttribute("href")]),
      ),
    ).toEqual(
      Object.fromEntries(
        Object.entries(paths).map(([lang, href]) => [lang, "https://saseon.xiyo.dev" + href]),
      ),
    );
  });

  it("links to the other language in its header", () => {
    const switcher = document.querySelector(`header a[lang="${other}"][hreflang="${other}"]`);
    expect(switcher?.getAttribute("href")).toBe(paths[other]);
    expect(switcher?.textContent.trim()).toBe(other === "en" ? en.language : ko.language);
  });

  it("keeps each language's words on its own pages", () => {
    const body = document.body.cloneNode(true) as HTMLElement;
    if (locale === "ko") {
      expect(body.textContent).toMatch(/\p{Script=Hangul}/u);
      return;
    }
    for (const element of body.querySelectorAll('[lang="ko"]')) element.remove();
    expect(body.textContent).not.toMatch(/\p{Script=Hangul}/u);
    for (const element of body.querySelectorAll("[alt], [title], [aria-label]")) {
      for (const name of ["alt", "title", "aria-label"]) {
        expect(element.getAttribute(name) ?? "").not.toMatch(/\p{Script=Hangul}/u);
      }
    }
  });

  if (base === "/" || /^\/parts\/[\w-]+\/$/.test(base)) {
    it("shows one UI dependency on the homepage and each component page", () => {
      const manifests = [...document.querySelectorAll("pre code")]
        .map((block) => block.textContent.trim())
        .filter((code) => code.startsWith("[dependencies]"));
      expect(manifests).toHaveLength(1);
      expect(manifests[0].split("\n")).toEqual([
        "[dependencies]",
        expect.stringMatching(/^saseon = /),
      ]);
      expect(document.body.textContent).not.toContain("saseon-gpui");
    });
  }

  if (base === "/parts/") {
    it("lists every part once, under a group its list goes to", () => {
      const sections = [...document.querySelectorAll("main section")];
      const ids = sections.map((section) => section.querySelector("h2")?.id);
      const jumps = [...document.querySelectorAll('main nav a[href^="#"]')];
      expect(jumps.map((link) => link.getAttribute("href"))).toEqual(ids.map((id) => `#${id}`));
      const listed = sections.flatMap((section) =>
        [...section.querySelectorAll("li a")].map((link) => link.getAttribute("href")),
      );
      const all = pages.filter((page) => page.startsWith(path) && page !== path);
      expect(listed.length).toBe(all.length);
      expect(new Set(listed)).toEqual(new Set(all));
    });
  }

  if (/^\/(ko\/)?parts\/[\w-]+\/$/.test(path)) {
    it("opens its own group in the list beside it, and marks itself there", () => {
      const open = document.querySelectorAll("aside details[open]");
      expect(open.length).toBe(1);
      expect(open[0].querySelector('[aria-current="page"]')).not.toBeNull();
    });

    it("draws its examples and fills its tables", () => {
      expect(under(document, "examples").some((element) => element.querySelector("iframe"))).toBe(
        true,
      );
      const words = locale === "ko" ? ko : en;
      const api = under(document, "api");
      expect(
        rows(api) > 0 || api.some((element) => element.textContent.includes(words.part_api_none)),
      ).toBe(true);
      const keyboard = under(document, "keyboard");
      expect(
        rows(keyboard) > 0 ||
          keyboard.some((element) => element.textContent.includes(words.part_keyboard_none)),
      ).toBe(true);
      const tokens = under(document, "tokens");
      expect(
        rows(tokens) > 0 ||
          tokens.some((element) => element.textContent.includes(words.part_tokens_none)),
      ).toBe(true);
    });
  }
});
