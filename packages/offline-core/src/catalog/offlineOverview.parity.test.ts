/**
 * Parité de la synthèse de l'écran hors ligne et de l'avancement d'un lot
 * avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/catalog/{offline_overview,queue_lot}.rs`).
 */
import { describe } from "vitest";
import type { DownloadStatus } from "../core/store";
import { readyBytesOf, summarizeOffline, type OverviewEntry } from "./offlineOverview";
import { advanceQueueLot, type LotLiveReading, type QueueLot } from "./queueLot";

import { parityCases } from "@tentacle-tv/core/parity";

/** Un flottant calculé s'écrit en texte : le Rust le compare au chiffre près (`parity_exact.rs`). */
const exact = <T>(value: T): unknown =>
  JSON.parse(JSON.stringify(value), (_key, item: unknown) => (typeof item === "number" && !Number.isInteger(item) ? `f64:${item}` : item));

interface LiveRow extends LotLiveReading {
  fileId: number;
}
interface Snapshot {
  entries: OverviewEntry[];
  live: LiveRow[];
}

const STATUSES: DownloadStatus[] = ["queued", "downloading", "paused", "complete", "error", "canceled", "downloading", "complete"];
const SIZES: Array<number | null> = [1_000, null, 0, 5_000_000, -1, 2_500.5];

/** Une photo de la file au tour `turn` : statuts, tailles et lectures en direct tournent. */
function snapshot(turn: number, files: number): Snapshot {
  const entries: OverviewEntry[] = [];
  const live: LiveRow[] = [];
  for (let file = 0; file < files; file += 1) {
    const mix = turn * 3 + file * 5;
    // Un fichier peut quitter la liste (retiré), y revenir, ou y figurer deux fois.
    if (mix % 11 === 10) continue;
    const expectedSize = SIZES[(mix + file) % SIZES.length]!;
    const entry: OverviewEntry = { id: file + 1, status: STATUSES[mix % STATUSES.length]!, bytesDone: (mix * 137) % 6_000, expectedSize };
    if (mix % 3 === 0) entry.pausedByUser = mix % 2 === 0;
    entries.push(entry);
    if (mix % 13 === 12) entries.push({ ...entry, status: STATUSES[(mix + 1) % STATUSES.length]!, bytesDone: entry.bytesDone + 1 });
    if (mix % 4 !== 3) {
      const reading: LiveRow = { fileId: file + 1, bytesDone: (mix * 211) % 7_000, expectedSize: mix % 5 === 0 ? null : SIZES[mix % SIZES.length]! };
      if (mix % 3 !== 1) reading.rateBps = mix % 9 === 0 ? null : (mix % 7) * 1_000;
      live.push(reading);
    }
  }
  return { entries, live };
}

const reader = (live: LiveRow[]) => (fileId: number) => live.find((row) => row.fileId === fileId);

const OVERVIEW_INPUTS: Array<{ name: string; input: Snapshot }> = [];
for (let turn = 0; turn < 120; turn += 1) OVERVIEW_INPUTS.push({ name: `photo ${turn}`, input: snapshot(turn, turn % 7) });

const LOT_INPUTS: Array<{ name: string; input: { steps: Snapshot[] } }> = [];
for (let scenario = 0; scenario < 60; scenario += 1) {
  const steps: Snapshot[] = [];
  for (let step = 0; step < 5; step += 1) steps.push(snapshot(scenario * 2 + step, 1 + (scenario % 5)));
  // Une file vidée referme le lot ; la même photo deux fois garde les mêmes membres.
  if (scenario % 6 === 5) steps.splice(2, 0, { entries: steps[1]!.entries.map((entry) => ({ ...entry, status: "complete" as const })), live: [] });
  if (scenario % 4 === 3) steps.push(steps[steps.length - 1]!);
  LOT_INPUTS.push({ name: `scénario ${scenario}`, input: { steps } });
}

describe("synthèse et lot de la file hors ligne — parité", () => {
  parityCases("offline/catalog.offlineOverview.cases.json", OVERVIEW_INPUTS, (input) => exact({
    overview: summarizeOffline(input.entries, reader(input.live)),
    withoutLive: summarizeOffline(input.entries),
    readyBytes: readyBytesOf(input.entries),
  }));
  parityCases("offline/catalog.queueLot.cases.json", LOT_INPUTS, (input) => {
    let lot: QueueLot | null = null;
    return exact(input.steps.map((step) => {
      const advanced = advanceQueueLot(lot, step.entries, reader(step.live));
      lot = advanced.lot;
      return { lot: advanced.lot === null ? null : { members: [...advanced.lot.members], peakRatio: advanced.lot.peakRatio }, progress: advanced.progress };
    }));
  });
});
