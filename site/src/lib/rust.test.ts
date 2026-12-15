// The extractor that reads the part pages' API, examples and keys out of the Rust, on the shapes saseon writes.
import { describe, expect, it } from "vite-plus/test";
import { api, examples, keys } from "./rust.ts";

describe("api", () => {
  const source = `pub struct Thing {
    on: bool,
}

impl Thing {
    /// A thing, off.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            on: false,
        }
    }

    /// Turn it on. More words.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// How many there are.
    pub fn count(&self) -> usize {
        1
    }

    /// Add count more.
    pub fn append(&mut self, count: usize, cx: &mut App) {}

    fn private(&self) {}
}

impl StatefulInteractiveElement for Thing {}

impl Styled for Thing {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
`;
  const read = api(source, "Thing", "src/thing.rs");

  it("reads new's arguments and each builder's default from new", () => {
    expect(read.made).toBe("id: impl Into<ElementId>");
    expect(read.builders.find((builder) => builder.name === "on")).toMatchObject({
      takes: "on: bool",
      default: "false",
      doc: "Turn it on.",
    });
  });

  it("leaves the receiver out, & and &mut alike, and private functions", () => {
    const takes = Object.fromEntries(read.builders.map((builder) => [builder.name, builder.takes]));
    expect(takes.count).toBe("");
    expect(takes.append).toBe("count: usize, cx: &mut App");
    expect(takes.style).toBe("");
    expect(takes).not.toHaveProperty("private");
  });

  it("lists a trait with no body, and gives it no other trait's methods", () => {
    expect(read.traits).toEqual(["StatefulInteractiveElement", "Styled"]);
    expect(read.builders.find((builder) => builder.name === "style")?.trait).toBe("Styled");
  });

  it("reads a type made without new", () => {
    const named = api(
      'impl IconName {\n    pub fn path(self) -> &\'static str {\n        ""\n    }\n}\n',
      "IconName",
      "src/icon.rs",
    );
    expect(named.made).toBeUndefined();
    expect(named.builders.map((builder) => builder.name)).toEqual(["path"]);
  });
});

describe("examples and keys", () => {
  const part = `pub(super) const EXAMPLES: [&str; 2] = ["thing", "lit"];

pub(super) const KEYS: [(&str, &str); 1] = [("Tab", "focus")];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "lit" => lit(demo).into_any_element(),
        _ => thing(demo).into_any_element(),
    }
}

fn thing(demo: &Demo) -> impl IntoElement {
    Thing::new("thing")
}

fn lit(demo: &Demo) -> impl IntoElement {
    Thing::new("lit").on(true)
}
`;

  it("finds each example's function, the first by the last arm", () => {
    expect(examples(part, "thing.rs").map(({ name, code }) => [name, code.split("\n")[0]])).toEqual(
      [
        ["thing", "fn thing(demo: &Demo) -> impl IntoElement {"],
        ["lit", "fn lit(demo: &Demo) -> impl IntoElement {"],
      ],
    );
  });

  it("reads a one-example part's single call", () => {
    const one = `pub(super) const EXAMPLES: [&str; 1] = ["thing"];

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    thing(demo).into_any_element()
}

fn thing(demo: &Demo) -> impl IntoElement {
    Thing::new("thing")
}
`;
    expect(examples(one, "thing.rs").map(({ name }) => name)).toEqual(["thing"]);
  });

  it("reads the keys, and none", () => {
    expect(keys(part, "thing.rs")).toEqual([{ keys: "Tab", does: "focus" }]);
    expect(keys("pub(super) const KEYS: [(&str, &str); 0] = [];\n", "label.rs")).toEqual([]);
  });
});
