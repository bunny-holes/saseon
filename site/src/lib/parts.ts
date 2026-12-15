// The parts of saseon with a page, in the order of the list. What a page shows of its part is read out of the Rust
// (`rust.ts`); what is here is what the Rust cannot say: when to use it, and the GPUI Kit part it answers to. The
// gallery's `Part::name`s must be these and no others (`partNames`).

import * as messages from "#lib/paraglide/messages.js";

/** A message of the page's language. */
export type Message = () => string;

export interface Part {
  /** Its name in the page's address and in the gallery's `?part=`. */
  name: string;
  /** Its types, each by its path in saseon and the file that writes it. */
  types: { type: string; module: string; file: string }[];
  /** GPUI Kit's part it answers to, by its module in `gpui-component`; none when it is saseon's own. */
  kit?: string;
  /** Files whose drawing the part's tokens are read from, beside its types' files. */
  draws?: string[];
  /** When to use it. */
  use: Message;
}

export const parts: Part[] = [
  {
    name: "button",
    types: [{ type: "Button", module: "button", file: "src/button.rs" }],
    kit: "button::Button",
    use: messages.part_button,
  },
  {
    name: "checkbox",
    types: [{ type: "Checkbox", module: "checkbox", file: "src/checkbox.rs" }],
    kit: "checkbox::Checkbox",
    use: messages.part_checkbox,
  },
  {
    name: "radio",
    types: [
      { type: "RadioGroup", module: "radio", file: "src/radio.rs" },
      { type: "Radio", module: "radio", file: "src/radio.rs" },
    ],
    kit: "radio::{Radio, RadioGroup}",
    // A radio's ring is the checkbox's indicator, drawn with a dot.
    draws: ["src/checkbox.rs"],
    use: messages.part_radio,
  },
  {
    name: "switch",
    types: [{ type: "Switch", module: "switch", file: "src/switch.rs" }],
    kit: "switch::Switch",
    use: messages.part_switch,
  },
];

/** The part named `name`. */
export function partNamed(name: string): Part | undefined {
  return parts.find((part) => part.name === name);
}

/** The heading of a part's page: its types' names. */
export function title(part: Part): string {
  return part.types.map(({ type }) => type).join(", ");
}

/**
 * The names `gallery/src/parts.rs` gives its parts (`Self::Button => "button"`), checked against {@link parts}: each
 * must be on both sides.
 */
export function partNames(partsRs: string): string[] {
  const names = [...partsRs.matchAll(/Self::\w+ => "([\w-]+)",/g)].map(([, name]) => name);
  const listed = parts.map((part) => part.name);
  for (const name of names) {
    if (!listed.includes(name)) throw new Error(`gallery/src/parts.rs: ${name} has no page`);
  }
  for (const name of listed) {
    if (!names.includes(name)) throw new Error(`gallery/src/parts.rs: no part named ${name}`);
  }
  return names;
}

/** The message named `key`; a name with no words stops the build, in English and Korean alike. */
export function message(key: string): Message {
  const found = (messages as unknown as Record<string, Message | undefined>)[key];
  if (typeof found !== "function") throw new Error(`messages/*.json: no ${key}`);
  return found;
}

/** An example's heading and its line, by the part's and the example's names. */
export function exampleWords(part: string, example: string): { title: Message; says: Message } {
  const key = `example_${part}_${example}`.replaceAll("-", "_");
  return { title: message(key), says: message(`${key}_says`) };
}
