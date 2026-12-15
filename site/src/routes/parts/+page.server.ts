import partsRs from "../../../../gallery/src/parts.rs?raw";
import { partNames } from "#lib/parts.ts";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = () => ({ names: partNames(partsRs) });
