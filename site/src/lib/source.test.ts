// The screens of dots the homepage draws, read out of the letters a test of the crate keeps of them.
import { expect, it } from "vite-plus/test";
import { dotScreens } from "./source.ts";

const head = "---\nsource: src/board/dots.rs\nexpression: picture\n---\n";

it("reads the lit dots of each screen, and the room of its name where no dot stands", () => {
  const read = dotScreens(`${head}there\n @ @ .\n@     .\n @ @ .\n\na free cell\n @ .\n. .\n`);
  expect(Object.keys(read)).toEqual(["there", "a free cell"]);
  expect(read.there).toEqual({
    lit: [
      [1, 0],
      [3, 0],
      [0, 1],
      [1, 2],
      [3, 2],
    ],
    room: { left: 2, top: 1, right: 4, bottom: 1 },
  });
  expect(read["a free cell"]).toEqual({ lit: [[1, 0]] });
});

it("stops on a screen with no lit dot", () => {
  expect(() => dotScreens(`${head}there\n . .\n. .\n`)).toThrow('no dot is lit under "there"');
});
