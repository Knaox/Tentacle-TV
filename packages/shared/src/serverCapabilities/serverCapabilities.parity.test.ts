/**
 * Parité de la règle des capacités avec le cœur Rust
 * (`core/crates/tentacle-core/src/capabilities/resolve.rs`) : les mêmes
 * entrées, les mêmes réponses — cas communs `core/parity/capabilities/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  SERVER_CAPABILITY_KEYS, missingServerCapabilities, newestMissingSince, resolveServerCapabilities,
  type ServerCapabilitiesSource,
} from "./serverCapabilities";

const VERSIONS = [
  "1.22.3", "1.23.0", "1.23.9", "1.24.0", "v1.24.0", "V1.25.0", "1.25.0", "1.26.0", "1.27.0", "1.27.1", "1.29.0", "1.30.0",
  "1.31.0", "1.31.1", "1.40.0", "1.40.0+preview.abc12345", "1.41.0", "1.49.99", "1.50.0", "2.0.0", "9.9.9",
  " 1.40.0 ", "1.40", "1", "1.40.0-rc.1", "1.40.x", "preview", "v", "1..5", "1. 40.0", "01.040.000", "1.40.0.9",
];

const INPUTS: ParityInput<unknown>[] = [
  ...VERSIONS.map((version) => ({ name: `sans déclaration, version « ${version} »`, input: { version } })),
  { name: "déclaration : la liste fait foi, réduite aux clés connues", input: { version: "9.9.9", capabilities: ["admin.remoteAccess", "future.thing", 42] } },
  { name: "déclaration vide : rien, même pour une version récente", input: { version: "9.9.9", capabilities: [] } },
  { name: "déclaration sans version", input: { capabilities: ["jellyfin.health", "reco.trending"] } },
  { name: "déclaration dans le désordre, avec un doublon", input: { capabilities: ["reco.trending", "jellyfin.health", "reco.trending"] } },
  { name: "déclaration complète", input: { version: "1.0.0", capabilities: SERVER_CAPABILITY_KEYS } },
  { name: "déclaration qui n'est pas une liste : la version décide", input: { version: "1.30.0", capabilities: "jellyfin.health" } },
  { name: "une clé d'Object.prototype n'est pas une capacité", input: { capabilities: ["toString", "constructor", "jellyfin.health"] } },
  { name: "réponse vide", input: {} },
  { name: "version qui n'est pas un texte", input: { version: 3 } },
  { name: "version vide", input: { version: "" } },
  { name: "pas de réponse", input: null },
  { name: "un texte au lieu d'un objet", input: "1.40.0" },
  { name: "une liste au lieu d'un objet", input: ["jellyfin.health"] },
  { name: "un nombre au lieu d'un objet", input: 140 },
];

describe("capacités du serveur — parité", () => {
  parityCases("capabilities/resolve.cases.json", INPUTS, (input) => {
    const resolved = resolveServerCapabilities(input as ServerCapabilitiesSource | null);
    return {
      resolved: [...resolved],
      missing: missingServerCapabilities(resolved),
      newestMissingSince: newestMissingSince(resolved),
    };
  });
});
