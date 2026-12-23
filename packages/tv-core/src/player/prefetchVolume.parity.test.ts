/**
 * Parité du préchargement en volume avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/prefetch_volume.rs`) :
 * débit de la source, avance d'AVPlayer et de PrismCore, fin de la barre —
 * cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import {
  avPlayerForwardBufferSec, bufferedEnd, PREFETCH_VOLUME, prismPrefetch, streamByteRate, type StreamSize,
} from "./prefetchVolume";

import { parityCases } from "@tentacle-tv/core/parity";

type Bar = Parameters<typeof bufferedEnd>[0];
interface Input {
  size: StreamSize;
  loopback: boolean;
  /** Absent : débit inconnu. */
  byteRate?: number | null;
  bar: Bar;
}

const MB = 1024 * 1024;

/** Ce qu'on sait du poids de la source : champs absents, nuls, négatifs, vrais. */
const SIZES: StreamSize[] = [
  {},
  { sizeBytes: null, durationSec: null, bitrateBps: null },
  { sizeBytes: 200 * MB, durationSec: 1200, bitrateBps: 99_000_000 },
  { bitrateBps: 8_000_000 },
  { sizeBytes: 200 * MB, bitrateBps: 8_000_000 },
  { sizeBytes: 0, durationSec: 0 },
  { sizeBytes: 800 * MB, durationSec: 2700 },
  { sizeBytes: -5, durationSec: 1200, bitrateBps: 4_000_000 },
  { sizeBytes: 40_000 * MB, durationSec: 7200.4 },
  { durationSec: 5400, bitrateBps: 0 },
  { durationSec: 12.2, bitrateBps: 120_000_000 },
  { sizeBytes: 3 * MB, durationSec: 0.5 },
];
/** Le débit donné aux avances : inconnu, nul, lent, moyen, lourd, fractionnaire. */
const RATES: Array<number | null | undefined> = [undefined, null, 0, -1, 100, 174_762.67, 1_000_000, 2_500_000, 8_000_000, 15_000_000, 100_000_000, 0.001];

/** La barre : mémoire d'AVPlayer, intervalles du disque (en ordre ou non, contigus ou non), durée, marge. */
const BARS: Bar[] = [
  { position: 100, playable: 160, durationSec: 1200 },
  { position: 100, playable: 0 },
  { position: 100, playable: 110, ranges: [{ start: 0, end: 540 }], durationSec: 1200 },
  { position: 30, playable: 40, ranges: [{ start: 0, end: 1200 }], durationSec: 1200 },
  { position: 100, playable: 110, ranges: [{ start: 600, end: 900 }] },
  { position: 10, playable: 20, ranges: [{ start: 306, end: 500 }, { start: 0, end: 300 }] },
  { position: 10, playable: 20, ranges: [{ start: 0, end: 1300 }], durationSec: 1200 },
  { position: 10, playable: 20, ranges: [{ start: 308, end: 500 }, { start: 0, end: 300 }] },
  { position: 10, playable: 20, ranges: [{ start: 307, end: 500 }, { start: 0, end: 300 }] },
  { position: 10, playable: 20, ranges: [{ start: 302, end: 500 }, { start: 0, end: 300 }], slackSec: 1 },
  { position: 10, playable: 20, ranges: [{ start: 301, end: 500 }, { start: 0, end: 300 }], slackSec: 1 },
  { position: 10, playable: 20, ranges: [{ start: 300, end: 500 }, { start: 0, end: 300 }], slackSec: 0 },
  { position: 10, playable: 20, ranges: [], durationSec: null },
  { position: 10, playable: 20, ranges: [{ start: 0, end: 15 }, { start: 0, end: 90 }, { start: 0, end: 60 }] },
  { position: 50, playable: 20, ranges: [{ start: 400, end: 900 }, { start: 55, end: 200 }, { start: 205, end: 395 }, { start: 100, end: 150 }] },
  { position: 0, playable: 0, ranges: [{ start: 5, end: 9 }, { start: 5, end: 30 }, { start: 5, end: 12 }], durationSec: 0 },
  { position: 1500, playable: 1600, durationSec: 1200 },
  { position: 10, playable: 20.5, ranges: [{ start: 27.5, end: 40.25 }, { start: 27.6, end: 80 }], durationSec: -1 },
];

const COUNT = SIZES.length * RATES.length + BARS.length;
const INPUTS: Array<{ name: string; input: Input }> = [];
for (let i = 0; i < COUNT; i++) {
  const size = SIZES[i % SIZES.length];
  // Chaque taille face à chaque débit (les deux listes ont la même longueur : le débit avance d'un cran par tour).
  const byteRate = RATES[(i + Math.floor(i / SIZES.length)) % RATES.length];
  const input: Input = { size, loopback: i % 5 === 4, bar: BARS[i % BARS.length] };
  if (byteRate !== undefined) input.byteRate = byteRate;
  INPUTS.push({ name: `préchargement ${i} · source ${JSON.stringify(size)} · débit ${byteRate} · barre n° ${i % BARS.length}`, input });
}

describe("préchargement en volume — parité", () => {
  parityCases("playback/recovery.prefetchVolume.cases.json", INPUTS, (input) => ({
    byteRate: streamByteRate(input.size),
    forward: avPlayerForwardBufferSec({ loopback: input.loopback, byteRate: input.byteRate ?? null, durationSec: input.size.durationSec }),
    prism: prismPrefetch({ byteRate: input.byteRate ?? null, durationSec: input.size.durationSec }),
    end: bufferedEnd(input.bar),
    volume: PREFETCH_VOLUME,
  }));
});
