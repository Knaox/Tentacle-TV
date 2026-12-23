/**
 * Parité de la CORRESPONDANCE (« % pour vous ») avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/reco_match.rs`) : en connexion
 * directe, c'est le cœur qui annonce la correspondance des titres qu'il
 * recommande — même règle que le serveur. Cas communs :
 * `core/parity/discovery/recoMatch.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { PoolEntry } from "./generationJob";
import { assignMatches } from "./poolMatch";

interface Ranking { relevances: Array<number | null>; signalCount?: number }

const RELEVANCES: Array<Array<number | null>> = [
  [], [1], [0], [null], [1, 1, 1], [0.5, 0.25, 0, null, 0.1], [0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2, 0.1, 0],
  [0, 0, 0, 0], [0.49, 0.5, 0.51], [2, -1, 0.3],
];
const SIGNALS: Array<number | undefined> = [undefined, 0, 5, 6, 15, 30, 60, 500];

const cases: ParityInput<Ranking>[] = RELEVANCES.flatMap((relevances, index) =>
  SIGNALS.slice(0, index % 2 === 0 ? SIGNALS.length : 3).map((signalCount, rank) => ({
    name: `classement ${index + 1} — confiance ${rank + 1}`,
    input: signalCount === undefined ? { relevances } : { relevances, signalCount },
  })));

describe("correspondance d'un classement — parité", () => {
  parityCases("discovery/recoMatch.cases.json", cases, ({ relevances, signalCount }) => {
    const ranked = relevances.map((relevance) => ({ breakdown: relevance === null ? {} : { relevance } }) as unknown as PoolEntry);
    assignMatches(ranked, signalCount);
    return ranked.map((entry) => entry.match);
  });
});
