import groupsRs from "../../../../gallery/src/groups.rs?raw";
import partsRs from "../../../../gallery/src/parts.rs?raw";
import { partGroups, partNames } from "#lib/parts.ts";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = () => {
  partNames(partsRs);
  return { groups: partGroups(groupsRs, partsRs) };
};
