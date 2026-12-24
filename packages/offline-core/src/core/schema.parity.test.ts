/**
 * Parité du schéma de la base locale avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/engine/schema.rs`) : les paliers sont
 * FIGÉS, et doivent être les mêmes à l'octet près — les deux moteurs ouvrent
 * le même fichier.
 */
import { describe } from "vitest";
import { MIGRATIONS } from "./schema";

import { parityCases } from "@tentacle-tv/core/parity";

describe("schéma de la base locale — parité", () => {
  parityCases("offline/engine.schema.cases.json", [{ name: "les paliers, dans l'ordre", input: "migrations" }], () => [...MIGRATIONS]);
});
