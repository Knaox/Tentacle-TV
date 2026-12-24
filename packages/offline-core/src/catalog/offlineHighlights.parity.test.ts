/**
 * Parité des mises en avant du catalogue hors ligne avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/catalog/offline_highlights.rs`) :
 * « Reprendre », le bandeau, « À suivre », l'épisode à lire d'une série.
 */
import { describe } from "vitest";
import type { DownloadListEntry } from "../core/listing";
import { isInProgress, pickHeroEntries, pickNextUpEntries, pickResumeEntries, pickSeriesPlayTarget, remainingTicks } from "./offlineHighlights";

import { parityCases } from "@tentacle-tv/core/parity";

type Entry = Record<string, string | number | boolean | null>;
const SERIES: Array<[string | null, string | null]> = [["s1", "Les Shadoks"], ["s2", "Étoiles"], [null, "Étoiles"], [null, null], ["", "Æon"]];
const NUMBERS: Array<number | null> = [1, 2, 3, null, 4, 2];

function entryOf(turn: number): Entry {
  const [seriesId, seriesName] = SERIES[(turn + (turn >> 2)) % SERIES.length]!;
  return {
    itemId: `t${turn}`,
    status: turn % 9 === 8 ? "downloading" : "complete",
    kind: [null, "movie", "episode", "episode"][turn % 4]!,
    title: turn % 6 === 5 ? null : `Titre ${turn % 5}`,
    seriesName,
    seriesId,
    seasonId: null,
    indexNumber: NUMBERS[(turn * 5) % NUMBERS.length]!,
    parentIndexNumber: NUMBERS[(turn + 1) % NUMBERS.length]! === null ? null : 1 + (turn % 2),
    runtimeTicks: [36_000_000_000, null, 0, 1_000][turn % 4]!,
    played: turn % 3 === 0,
    positionTicks: [0, 500, 12_000_000_000, 0, 40_000_000_000][turn % 5]!,
    createdAt: 1_700_000_000_000 + ((turn * 13) % 7) * 1_000,
    lastPlayedAt: [null, 1_700_000_900_000, 1_700_000_100_000, 1_700_000_900_000][turn % 4]!,
  };
}

const MAXES: Array<number | null> = [null, 0, 1, 3, 2.7, -1, 100, -2.5];
const INPUTS: Array<{ name: string; input: { entries: Entry[]; max: number | null } }> = [];
for (let scenario = 0; scenario < 110; scenario += 1) {
  const entries: Entry[] = [];
  for (let i = 0; i < scenario % 12; i += 1) entries.push(entryOf(scenario * 3 + i * (1 + (scenario % 5))));
  // Deux fois le même titre ne doit rien casser : les identifiants restent uniques ici.
  const unique = entries.filter((entry, index) => entries.findIndex((other) => other.itemId === entry.itemId) === index);
  INPUTS.push({ name: `catalogue ${scenario}, au plus ${MAXES[scenario % MAXES.length]}`, input: { entries: unique, max: MAXES[scenario % MAXES.length]! } });
}

describe("mises en avant du catalogue hors ligne — parité", () => {
  parityCases("offline/catalog.offlineHighlights.cases.json", INPUTS, (input) => {
    const entries = input.entries as unknown as DownloadListEntry[];
    const max = input.max ?? undefined;
    const ids = (list: DownloadListEntry[]) => list.map((entry) => entry.itemId);
    return {
      resume: ids(pickResumeEntries(entries, max)),
      hero: ids(pickHeroEntries(entries, max)),
      nextUp: ids(pickNextUpEntries(entries, max)),
      target: pickSeriesPlayTarget(entries)?.itemId ?? null,
      inProgress: entries.map(isInProgress),
      remaining: entries.map(remainingTicks),
    };
  });
});
