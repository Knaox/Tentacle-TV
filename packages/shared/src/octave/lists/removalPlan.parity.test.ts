/**
 * Parité du RETRAIT d'une playlist avec le cœur Rust (`core/crates/tentacle-core/src/octave/selection/removal.rs`) —
 * cas communs `core/parity/octave/removal.cases.json` : `removalPlan`, puis `restoreOrder` des entrées retirées
 * (mélangées), rejoués par la porte (`octave.selection` › `removal`, `restoreOrder`).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MusicTrack, PendingMusicItem } from "../../music";
import type { ListRow } from "../pendingMerge";
import { seededRandom } from "../octaveParityKit.parity.test";
import { removalCount, removalPlan, restoreOrder } from "./removalPlan";

type Input = { rows: ListRow[]; keys: string[]; pending: PendingMusicItem[]; shuffle: number[] };

function cases(): ParityInput<Input>[] {
  const out: ParityInput<Input>[] = [];
  for (let seed = 1; seed <= 90; seed += 1) {
    const rand = seededRandom(seed * 7_727);
    const rows: ListRow[] = [];
    const pending: PendingMusicItem[] = [];
    const length = Math.floor(rand() * 9);
    for (let i = 0; i < length; i += 1) {
      const external = rand() < 0.4 ? { pluginId: "sillon", id: `x${i}` } : null;
      if (rand() < 0.7) {
        const jellyfinId = rand() < 0.85 ? `jf${i}` : null;
        const track = { key: `t${i}`, title: `T${i}`, jellyfinId, external } as unknown as MusicTrack;
        rows.push({ rowKey: `t${i}`, track, pending: null, entryId: `e${i}` });
      } else {
        const op = `o${i}`;
        const track = { key: `w${i}`, title: `W${i}`, jellyfinId: null, external } as unknown as MusicTrack;
        rows.push({ rowKey: `pending:${op}`, track, pending: { operationId: op, failed: false, note: null }, entryId: null });
        if (rand() < 0.7) {
          const position = rand() < 0.2 ? null : Math.floor(rand() * 10);
          const duplicate = rand() < 0.3 ? true : rand() < 0.5 ? false : undefined;
          pending.push({ operationId: op, externalId: `p${i}`, position, ...(duplicate !== undefined && { duplicate }) } as unknown as PendingMusicItem);
        }
      }
    }
    const keys = rows.filter(() => rand() < 0.5).map((row) => row.rowKey);
    if (rand() < 0.2) keys.push("absent");
    const shuffle = rows.map(() => rand());
    out.push({ name: `retrait n° ${seed}`, input: { rows, keys, pending, shuffle } });
  }
  return out;
}

describe("parité — retrait d'une playlist", () => {
  parityCases("octave/removal.cases.json", cases(), ({ rows, keys, pending, shuffle }) => {
    const plan = removalPlan(rows, new Set(keys), pending);
    // L'ordre de remise ne dépend pas de l'ordre reçu : on le mélange (de façon tirée, rejouable).
    const mixed = plan.entries.map((e, i) => ({ e, w: shuffle[i] ?? 0 })).sort((a, b) => a.w - b.w).map(({ e }) => e);
    return { plan, count: removalCount(plan), mixed, restored: restoreOrder(mixed) };
  });
});
