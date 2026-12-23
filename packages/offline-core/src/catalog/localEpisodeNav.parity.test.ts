/**
 * Parité de l'épisode précédent / suivant parmi les titres gardés avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/catalog/local_episode_nav.rs`).
 */
import { describe } from "vitest";
import type { DownloadListEntry } from "../core/listing";
import { findAdjacentLocalEpisodes } from "./localEpisodeNav";

import { parityCases } from "@tentacle-tv/core/parity";

type Entry = Record<string, string | number | boolean | null>;
const SERIES: Array<[string | null, string | null]> = [["s1", "Les Shadoks"], ["s1", "les shadoks"], [null, "Étoiles"], ["", "Étoiles"], ["s2", null], [null, null]];
const NUMBERS: Array<number | null> = [1, 2, 3, null, 1, 10];
const TITLES: Array<string | null> = ["Pilote", "pilote", "Épisode 2", "Episode 10", null, "", "Zèbre"];

function entryOf(turn: number): Entry {
  const [seriesId, seriesName] = SERIES[(turn * 3 + (turn >> 2)) % SERIES.length]!;
  return {
    itemId: `e${turn % 9}`,
    status: turn % 7 === 6 ? "downloading" : "complete",
    kind: turn % 8 === 7 ? "movie" : "episode",
    title: TITLES[turn % TITLES.length]!,
    seriesName,
    seriesId,
    seasonId: [null, "sa", "sb"][turn % 3]!,
    indexNumber: NUMBERS[(turn * 5) % NUMBERS.length]!,
    parentIndexNumber: NUMBERS[(turn + 2) % NUMBERS.length]!,
    runtimeTicks: turn % 4 === 0 ? null : 13_000_000_000 + turn,
    played: turn % 3 === 0,
    positionTicks: turn % 5,
    createdAt: 1_700_000_000_000 + turn,
    lastPlayedAt: turn % 2 === 0 ? null : 1_700_000_000_000 - turn,
  };
}

const INPUTS: Array<{ name: string; input: { entries: Entry[]; itemId: string | null } }> = [];
for (let scenario = 0; scenario < 160; scenario += 1) {
  const entries: Entry[] = [];
  for (let i = 0; i < 1 + (scenario % 9); i += 1) entries.push(entryOf(scenario * 2 + i * (1 + (scenario % 4))));
  const itemId = scenario % 17 === 16 ? null : scenario % 13 === 12 ? "" : scenario % 11 === 10 ? "absent" : `e${(scenario * 5) % 9}`;
  INPUTS.push({ name: `scénario ${scenario}, depuis ${JSON.stringify(itemId)}`, input: { entries, itemId } });
}

describe("épisode précédent / suivant gardé — parité", () => {
  parityCases("offline/catalog.localEpisodeNav.cases.json", INPUTS, (input) =>
    findAdjacentLocalEpisodes(input.entries as unknown as DownloadListEntry[], input.itemId ?? undefined));
});
