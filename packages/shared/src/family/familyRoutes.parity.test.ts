/**
 * Parité de la table des ROUTES de la Famille avec le cœur Rust
 * (`family/routes.rs`) : mêmes chemins, mêmes appelants, mêmes bornes — le
 * contrat réseau est GELÉ. Cas communs `core/parity/family/routes.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { FAMILY_ROUTES, familyPath, splitFamilyPath, type FamilyRouteName, type FamilyRouteSpec } from "./familyRoutes";

type Op =
  | { op: "table" }
  | { op: "familyPath"; name: FamilyRouteName; params?: Record<string, string> }
  | { op: "splitFamilyPath"; path: string };

const INPUTS: ParityInput<Op>[] = [{ name: "la table entière, dans l'ordre du contrat", input: { op: "table" } }];
const add = (name: string, input: Op) => INPUTS.push({ name, input });
const NAMES = Object.keys(FAMILY_ROUTES) as FamilyRouteName[];
const VALUES = ["0f8fad5b-d9cb-469f-a165-70867728950e", "a b/c?d=e&f#g", "é𝒜'()*!~._-", "%41:+,;=@$", ""];

for (const name of NAMES) {
  add(`familyPath — ${name}, sans paramètre`, { op: "familyPath", name });
  if (!FAMILY_ROUTES[name].path.includes(":")) continue;
  for (const value of VALUES) add(`familyPath — ${name}, « ${value} »`, { op: "familyPath", name, params: { userId: value, familyId: value } });
}
add("familyPath — un paramètre de trop est ignoré", { op: "familyPath", name: "overview", params: { userId: "x" } });
for (const name of NAMES) add(`splitFamilyPath — ${name}`, { op: "splitFamilyPath", path: FAMILY_ROUTES[name].path });
for (const path of ["/api/family", "/api/admin", "/api/other/x", ""]) add(`splitFamilyPath — « ${path} »`, { op: "splitFamilyPath", path });

function run(input: Op): unknown {
  switch (input.op) {
    case "table":
      return (Object.entries(FAMILY_ROUTES) as [string, FamilyRouteSpec][]).map(([name, spec]) => ({
        name, method: spec.method, path: spec.path, callers: spec.callers, rateLimit: spec.rateLimit ?? null,
      }));
    case "familyPath":
      try {
        return { path: familyPath(input.name, input.params) };
      } catch {
        return { path: null };
      }
    case "splitFamilyPath": return splitFamilyPath(input.path);
  }
}

describe("routes de la Famille — parité", () => {
  parityCases("family/routes.cases.json", INPUTS, run);
});
