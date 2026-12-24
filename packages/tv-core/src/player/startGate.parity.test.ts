/**
 * Parité du verrou de démarrage avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/start_gate.rs`) — cas
 * communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { holdsStart, START_GATE_FALLBACK_MS, startGateOpen, type StartGateState } from "./startGate";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  state: StartGateState;
  now: number;
  started: boolean;
}

const LOADED = 10_000;
const BOOLS = [false, true];
/** Le « prêt » du flux : à l'instant, peu après, juste avant le filet, au filet, après, dans le futur. */
const NOWS = [LOADED, LOADED + 500, LOADED + START_GATE_FALLBACK_MS - 1, LOADED + START_GATE_FALLBACK_MS, LOADED + START_GATE_FALLBACK_MS + 0.5, LOADED - 1];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const announcesFirstFrame of BOOLS) {
  for (const firstFrame of BOOLS) {
    for (const loadedAt of [null, LOADED, 0]) {
      for (const now of NOWS) {
        const started = INPUTS.length % 2 === 0;
        INPUTS.push({
          name: `annonce ${announcesFirstFrame}, première image ${firstFrame}, prêt ${loadedAt}, à ${now}, montrée ${started}`,
          input: { state: { announcesFirstFrame, loadedAt, firstFrame }, now, started },
        });
      }
    }
  }
}

describe("verrou de démarrage — parité", () => {
  parityCases("playback/recovery.startGate.cases.json", INPUTS, (input) => ({
    open: startGateOpen(input.state, input.now),
    holds: holdsStart(input.state.announcesFirstFrame, input.started),
  }));
});
