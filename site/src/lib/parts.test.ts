// The groups of parts, read out of the gallery's Rust in the shape it is written in.
import { describe, expect, it } from "vite-plus/test";
import groupsRs from "../../../gallery/src/groups.rs?raw";
import partsRs from "../../../gallery/src/parts.rs?raw";
import { groupWords, partGroups, partNames } from "./parts.ts";

const parts = `impl Part {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::OtpInput => "otp-input",
        }
    }
}
`;
const groups = (actions: string, fields: string) => `impl Group {
    pub(crate) const fn parts(self) -> &'static [Part] {
        match self {
            Self::Actions => &[${actions}],
            Self::Fields => &[
                ${fields},
            ],
        }
    }

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Actions => "actions",
            Self::Fields => "fields",
        }
    }

    pub(crate) const fn title(self) -> &'static str {
        match self {
            Self::Actions => "Actions",
            Self::Fields => "Fields",
        }
    }
}
`;

describe("partGroups", () => {
  it("reads each group's name and its parts, in their order", () => {
    expect(partGroups(groups("Part::Button", "Part::OtpInput"), parts)).toEqual([
      { name: "actions", parts: ["button"] },
      { name: "fields", parts: ["otp-input"] },
    ]);
  });

  it("stops on a part in no group, in two, or that is none", () => {
    expect(() => partGroups(groups("Part::Button", "Part::Button"), parts)).toThrow(
      "button is in 2 groups",
    );
    expect(() => partGroups(groups("Part::Button", ""), parts)).toThrow("otp-input is in 0 groups");
  });

  it("has words for every group of the gallery, and every part of the gallery in one", () => {
    const read = partGroups(groupsRs, partsRs);
    expect(read.flatMap((group) => group.parts).toSorted()).toEqual(partNames(partsRs).toSorted());
    for (const { name } of read) {
      expect(groupWords(name).title()).not.toBe("");
      expect(groupWords(name).says()).not.toBe("");
    }
  });
});
