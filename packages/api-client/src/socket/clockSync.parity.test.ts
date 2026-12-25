/**
 * Parité de l'horloge du serveur estimée avec le cœur Rust
 * (`core/crates/tentacle-core/src/watch_together/clock_sync.rs`) — cas communs
 * `core/parity/watch_together/clock_sync.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { getClockOffsetMs, getClockRttMs, recordClockSample, resetClockSamples } from "./clockSync";

const T = 1_794_000_000_000;
/** Un échange : parti à `at`, aller-retour `rtt`, serveur en avance de `offset` (trajet symétrique + `skew`). */
const pong = (at: number, rtt: number, offset: number, skew = 0): [number, number, number] =>
  [T + at, T + at + rtt / 2 + offset + skew, T + at + rtt];

/** Une gigue reproductible (générateur congruentiel). */
function jitter(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1_664_525) + 1_013_904_223) >>> 0;
    return state / 4_294_967_296;
  };
}
const noisy = (count: number, everyMs: number, offset: number, seed: number) => {
  const next = jitter(seed);
  return Array.from({ length: count }, (_, i) => pong(i * everyMs, 20 + Math.round(next() * 180), offset, Math.round((next() - 0.5) * 40)));
};

const INPUTS: ParityInput<{ pongs: Array<[number, number, number]>; readAt: number }>[] = [
  { name: "aucun échange", input: { pongs: [], readAt: T } },
  { name: "un échange net", input: { pongs: [pong(0, 40, 1_250)], readAt: T + 100 } },
  { name: "le plus petit aller-retour est retenu", input: { pongs: [pong(0, 180, 1_250, 30), pong(200, 38, 1_250), pong(400, 90, 1_250, -12)], readAt: T + 500 } },
  { name: "à aller-retour égal, le premier", input: { pongs: [pong(0, 40, 700, 3), pong(200, 40, 700, -3)], readAt: T + 300 } },
  { name: "aller-retour impair (demi-milliseconde)", input: { pongs: [pong(0, 37, -420)], readAt: T + 50 } },
  { name: "horloge locale en avance sur le serveur", input: { pongs: [pong(0, 60, -86_400_000)], readAt: T + 61 } },
  { name: "un échantillon de plus de trois minutes est oublié", input: { pongs: [pong(0, 12, 500), pong(170_000, 80, 520)], readAt: T + 181_000 } },
  { name: "tous trop vieux", input: { pongs: [pong(0, 12, 500)], readAt: T + 181_000 } },
  { name: "saut d'horloge : la fenêtre repart", input: { pongs: [pong(0, 30, 500), pong(5_000, 34, 9_500), pong(10_000, 90, 9_490)], readAt: T + 10_200 } },
  { name: "écart franc mais aller-retour trop long : pas un saut", input: { pongs: [pong(0, 30, 500), pong(5_000, 400, 9_500)], readAt: T + 5_500 } },
  { name: "pong reçu avant son ping (horloge reculée) : aller-retour nul", input: { pongs: [[T + 500, T + 900, T + 480]], readAt: T + 600 } },
  { name: "fenêtre pleine : le plus ancien sort", input: { pongs: [pong(0, 5, 100), ...noisy(24, 5_000, 100, 7)], readAt: T + 121_000 } },
  { name: "rafale de cinq puis cadence de séance, avec gigue", input: { pongs: [...noisy(5, 200, 3_333, 11), ...noisy(20, 5_000, 3_333, 13).map(([a, b, c]) => [a + 1_000, b + 1_000, c + 1_000] as [number, number, number])], readAt: T + 102_000 } },
  { name: "deux horloges qui dérivent (le décalage glisse)", input: { pongs: Array.from({ length: 40 }, (_, i) => pong(i * 5_000, 30 + (i % 7) * 9, 1_000 + i * 2)), readAt: T + 200_000 } },
];

describe("horloge du serveur — parité", () => {
  parityCases("watch_together/clock_sync.cases.json", INPUTS, ({ pongs, readAt }) => {
    resetClockSamples();
    for (const [t, serverTime, now] of pongs) recordClockSample(t, serverTime, now);
    return { offset: getClockOffsetMs(readAt), rtt: getClockRttMs(readAt) };
  });
});
