import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";
import { CORE_FEATURE_KEYS } from "./coreFeatureKeys";

it("les clés sont celles du registre du moteur, toutes et rien d'autre", () => {
  const table = readFileSync(fileURLToPath(new URL("../../../../core/FEATURES.md", import.meta.url)), "utf8");
  const declared = [...table.matchAll(/^\| `([\w.]+)`/gm)].map((line) => line[1]);
  expect([...CORE_FEATURE_KEYS].sort()).toEqual(declared.sort());
});
