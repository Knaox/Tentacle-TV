/**
 * Parité du saut pendant un transcodage avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/quality/transcode_seek.rs`) : la
 * cible cumulée, la phase d'attente, l'atterrissage.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  SEEK_LANDING_TOLERANCE_S, SEEK_SETTLE_MS, SEEK_SLOW_HINT_MS, SEEK_TIMEOUT_MS, accumulateSeek, nextSeekWaitChange, seekDueAt,
  seekLanded, seekWaitPhase, type PendingSeek, type SeekRequest,
} from "./transcodeSeek";

interface AccumulateInput {
  pending: PendingSeek | null;
  request: SeekRequest;
  base: number;
  now: number;
  duration: number;
}

const PENDING: Array<PendingSeek | null> = [null, { target: 100, lastAt: 1000 }, { target: 0, lastAt: 5 }, { target: 3590, lastAt: 99.5 }];
const REQUESTS = [
  { to: 0 }, { to: 50 }, { to: -5 }, { to: 99_999 }, { to: 1234.75 }, { by: 30 }, { by: -10 }, { by: -500 }, { by: 0 }, { by: 1e6 },
  { by: 0.25 },
  // Les deux à la fois : `to` l'emporte.
  { to: 12.5, by: 3 },
] as SeekRequest[];
const DURATIONS = [0, -1, 3600, 5400.25];
const BASES = [0, 42.5, 3600];
const NOWS = [0, 1234.5, 1_700_000_000_000];

const ACCUMULATE_INPUTS: ParityInput<AccumulateInput>[] = [];
PENDING.forEach((pending, pendingIndex) => {
  REQUESTS.forEach((request, requestIndex) => {
    DURATIONS.forEach((duration, durationIndex) => {
      const index = (pendingIndex * REQUESTS.length + requestIndex) * DURATIONS.length + durationIndex;
      const input = { pending, request, base: BASES[index % BASES.length], now: NOWS[index % NOWS.length], duration };
      ACCUMULATE_INPUTS.push({ name: `${JSON.stringify(pending)} · ${JSON.stringify(request)} · durée ${duration} · n° ${index}`, input });
    });
  });
});

const WAIT_INPUTS: ParityInput<{ since: number | null; now: number }>[] = [];
for (const since of [null, 0, 1000, 1_700_000_000_000]) {
  for (const elapsed of [-1, 0, 4_999, 5_000, 5_001, 59_999, 60_000, 60_001, 1e9, 4_999.5]) {
    WAIT_INPUTS.push({ name: `depuis ${since} · écoulé ${elapsed}`, input: { since, now: (since ?? 0) + elapsed } });
  }
}

type Sample = Parameters<typeof seekLanded>[0];
const LANDED_INPUTS: ParityInput<Sample>[] = [];
for (const target of [0, 100, 3600.5]) {
  for (const offset of [-3.01, -3, -2.99, 0, 11.99, 12, 12.01, -50, 50]) {
    for (const [advancing, buffering] of [[true, false], [true, true], [false, false], [false, true]]) {
      LANDED_INPUTS.push({
        name: `cible ${target} · écart ${offset} · avance ${advancing} · charge ${buffering}`,
        input: { target, position: target + offset, advancing, buffering },
      });
    }
  }
}

describe("saut pendant un transcodage — parité", () => {
  parityCases("playback/quality.seekAccumulate.cases.json", ACCUMULATE_INPUTS, ({ pending, request, base, now, duration }) => {
    const next = accumulateSeek(pending, request, base, now, duration);
    return { pending: next, dueAt: seekDueAt(next) };
  });

  parityCases("playback/quality.seekWait.cases.json", WAIT_INPUTS, ({ since, now }) => ({
    phase: seekWaitPhase(since, now), next: nextSeekWaitChange(since, now),
  }));

  parityCases("playback/quality.seekLanded.cases.json", LANDED_INPUTS, (sample) => seekLanded(sample));

  parityCases("playback/quality.seekConstants.cases.json", [{ name: "les délais du saut", input: null }], () => ({
    settleMs: SEEK_SETTLE_MS, slowHintMs: SEEK_SLOW_HINT_MS, timeoutMs: SEEK_TIMEOUT_MS, landingToleranceS: SEEK_LANDING_TOLERANCE_S,
  }));
});
