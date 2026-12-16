// What an app writes to take saseon, read out of the workspace's manifests: the homepage and each part's page show it.

import cargoToml from "../../../Cargo.toml?raw";
import galleryToml from "../../../gallery/Cargo.toml?raw";
import { asApp, crateVersion, linesStarting } from "./source.ts";

/** saseon's version, from the workspace's manifest. */
export const version = crateVersion(cargoToml);

/** saseon as an app's manifest takes it from crates.io: the release's minor version, as Cargo reads `0.6`. */
const saseon = `version = "${version.split(".").slice(0, 2).join(".")}"`;

/** The lines of an app's `[dependencies]`: GPUI as the gallery takes it, and saseon. */
export const dependencies = [
  "[dependencies]",
  ...linesStarting(galleryToml, ["gpui = "], "gallery/Cargo.toml").map((line) =>
    asApp(line, saseon, "gallery/Cargo.toml"),
  ),
  `saseon = { ${saseon} }`,
].join("\n");
