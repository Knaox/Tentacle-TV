/**
 * Parité de la clé d'une saison avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/catalog/season_key.rs`).
 */
import { describe } from "vitest";
import type { MediaItem } from "@tentacle-tv/shared";
import { seasonKey } from "./seasonKey";

import { parityCases } from "@tentacle-tv/core/parity";

const NUMBERS: Array<number | null | undefined> = [undefined, null, 0, 3, -1, 1.5, 1e21, 12, 0.000001, 1e-7];
const SEASONS: Array<string | null | undefined> = [undefined, null, "s3", "", "n3"];
const INPUTS: Array<{ name: string; input: Record<string, unknown> }> = [];
for (const ParentIndexNumber of NUMBERS) for (const SeasonId of SEASONS) {
  const input: Record<string, unknown> = { Id: "e", Name: "Épisode", Type: "Episode" };
  if (ParentIndexNumber !== undefined) input.ParentIndexNumber = ParentIndexNumber;
  if (SeasonId !== undefined) input.SeasonId = SeasonId;
  INPUTS.push({ name: `saison n° ${String(ParentIndexNumber)}, identifiant ${String(SeasonId)}`, input });
}

describe("clé d'une saison — parité", () => {
  parityCases("offline/catalog.seasonKey.cases.json", INPUTS, (input) => seasonKey(input as unknown as MediaItem));
});
