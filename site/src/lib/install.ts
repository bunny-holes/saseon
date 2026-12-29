// The homepage and each part page show the same single application dependency.
import cargoToml from "../../../Cargo.toml?raw";
import { crateVersion, linesStarting } from "./source.ts";

export const version = crateVersion(cargoToml);

// The macro paths in this checkout require a newer revision than the v0.7.0 tag.
const [repository] = linesStarting(cargoToml, ["repository = "], "Cargo.toml");
export const dependencies = [
  "[dependencies]",
  `saseon = { ${repository.replace("repository =", "git =")}, branch = "main" }`,
].join("\n");
