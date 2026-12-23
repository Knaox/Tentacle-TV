/**
 * Parité de l'état de Jellyfin dit par le serveur, dans la reprise des
 * téléviseurs, avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/server_outage.rs`) — cas
 * communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import type { Culprit } from "./playbackRecovery";
import { RETURN_RESTART_SKIP_MS, restartOnJellyfinReturn, serverOutageProbe } from "./serverOutage";

import { parityCases } from "@tentacle-tv/core/parity";

type Restart = Parameters<typeof restartOnJellyfinReturn>[0];
interface Input {
  now: number;
  prev: { downSince: number | null; downWhat: Culprit | null };
  restart: Restart;
}

const NOW = 200_000;
const BOOLS = [false, true];
const PREVS: Input["prev"][] = [];
for (const downSince of [null, 90_000, 0, NOW]) {
  for (const downWhat of [null, "media", "tentacle"] as const) PREVS.push({ downSince, downWhat });
}
/** La dernière relance : aucune, toute fraîche, à la borne, ancienne, dans le futur. */
const LAST = [null, NOW, NOW - RETURN_RESTART_SKIP_MS + 1, NOW - RETURN_RESTART_SKIP_MS, NOW - RETURN_RESTART_SKIP_MS - 1, NOW - 60_000, NOW + 10];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const started of BOOLS) {
  for (const ended of BOOLS) {
    for (const restarting of BOOLS) {
      for (const lost of BOOLS) {
        for (const lastRestartAt of LAST) {
          const prev = PREVS[INPUTS.length % PREVS.length];
          INPUTS.push({
            name: `démarrée ${started}, finie ${ended}, relance en vol ${restarting}, source perdue ${lost}, dernière relance ${lastRestartAt}`,
            input: { now: NOW, prev, restart: { now: NOW, started, ended, restarting, lastRestartAt, lost } },
          });
        }
      }
    }
  }
}

describe("l'état de Jellyfin dit par le serveur (téléviseurs) — parité", () => {
  parityCases("playback/recovery.serverOutage.cases.json", INPUTS, (input) => ({
    probe: serverOutageProbe(input.now, input.prev),
    restart: restartOnJellyfinReturn(input.restart),
  }));
});
