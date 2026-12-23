/**
 * Parité du retour de Jellyfin avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/jellyfin_return.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  decideJellyfinReturn, mpvStreamLost, returnStallDeadline, RETURN_WATCH_MS, withinReturnWatch,
} from "./jellyfinReturn";

type Ret = Parameters<typeof decideJellyfinReturn>[0];
type Mpv = Parameters<typeof mpvStreamLost>[0];
type Stall = Parameters<typeof returnStallDeadline>[0];
interface Input {
  ret: Ret;
  mpv: Mpv;
  watch: { now: number; returnedAt: number | null };
  stall: Stall;
}

const BOOLS = [false, true];
const T = 1_000;

/** Démarrée ou non, flux mort ou non, et ce que le moteur dit de son flux (absent, `null`, vrai, faux). */
const RETS: Ret[] = [];
for (const started of BOOLS) {
  for (const failedDuringOutage of BOOLS) {
    RETS.push({ started, failedDuringOutage });
    for (const streamLost of [null, true, false]) RETS.push({ started, failedDuringOutage, streamLost } as Ret);
  }
}

/** mpv : la lecture directe sous toutes ses coutures, puis quelques transcodages (toujours perdus). */
const MPVS: Mpv[] = [];
const CACHE_ENDS = [null, 0, 300, 594.9, 595, 595.1, 599.9, 600, 700];
const DURATIONS = [null, 0, -1, 600, 5, 4.9];
for (const cacheEof of [null, true, false]) {
  for (const cacheEndS of CACHE_ENDS) {
    for (const durationS of DURATIONS) MPVS.push({ transcoding: false, cacheEof, cacheEndS, durationS });
  }
}
for (const cacheEof of [null, true, false]) {
  MPVS.push({ transcoding: true, cacheEof, cacheEndS: 488, durationS: 600 }, { transcoding: true, cacheEof, cacheEndS: null, durationS: null });
}

/** La fenêtre d'après-retour, à ses bornes. */
const WATCHES: Input["watch"][] = [
  { now: T, returnedAt: null },
  { now: T, returnedAt: T },
  { now: T + RETURN_WATCH_MS - 1, returnedAt: T },
  { now: T + RETURN_WATCH_MS - 0.5, returnedAt: T },
  { now: T + RETURN_WATCH_MS, returnedAt: T },
  { now: T + RETURN_WATCH_MS + 1, returnedAt: T },
  { now: 0, returnedAt: T },
  { now: 0, returnedAt: 0 },
  { now: RETURN_WATCH_MS, returnedAt: 0 },
];

/** L'image arrêtée : avant, pendant, après le retour, et au bord de la fenêtre. */
const STALLS: Stall[] = [];
const STALLED = [null, 0, 200, T, 4_000, T + RETURN_WATCH_MS - 5_001, T + RETURN_WATCH_MS - 5_000, T + RETURN_WATCH_MS - 4_999, T + RETURN_WATCH_MS, 1234.5];
for (const returnedAt of [null, T, 0]) {
  for (const stalledSince of STALLED) {
    for (const reopened of BOOLS) STALLS.push({ now: 0, returnedAt, stalledSince, reopened });
  }
}

const COUNT = Math.max(RETS.length, MPVS.length, WATCHES.length, STALLS.length);
const INPUTS: ParityInput<Input>[] = [];
for (let i = 0; i < COUNT; i++) {
  const input: Input = { ret: RETS[i % RETS.length], mpv: MPVS[i % MPVS.length], watch: WATCHES[i % WATCHES.length], stall: STALLS[i % STALLS.length] };
  const { mpv, stall } = input;
  INPUTS.push({
    name: `retour ${i} · mpv ${mpv.transcoding ? "transcodage" : "direct"} ${mpv.cacheEof}/${mpv.cacheEndS}/${mpv.durationS} · arrêt ${stall.stalledSince} retour ${stall.returnedAt}`,
    input,
  });
}

describe("retour de Jellyfin — parité", () => {
  parityCases("playback/recovery.jellyfinReturn.cases.json", INPUTS, (input) => ({
    action: decideJellyfinReturn(input.ret),
    streamLost: mpvStreamLost(input.mpv),
    within: withinReturnWatch(input.watch.now, input.watch.returnedAt),
    deadline: returnStallDeadline(input.stall),
  }));
});
