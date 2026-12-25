/**
 * Parité du message d'une panne de Jellyfin avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/outage_notice.rs`) : chaque
 * phase, chaque état, l'occasion déjà dite ou non — cas communs
 * `core/parity/playback/`.
 */
import { describe } from "vitest";
import { outageNoticeOccasion, type JellyfinHealthState } from "@tentacle-tv/shared";
import type { OutagePhase } from "./jellyfinOutage";
import { outageNoticeOf } from "./outageNotice";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  phase: OutagePhase;
  state: JellyfinHealthState;
  recoveries: number;
  doneOccasion: string | null;
}

const STATES: JellyfinHealthState[] = ["up", "restarting", "shutting-down", "down", "starting"];
const PHASES: OutagePhase[] = ["none", "outage", "long", "recovering"];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const phase of PHASES) {
  for (const state of STATES) {
    for (const recoveries of [0, 1, 12]) {
      const long = phase === "long";
      // Rien de dit ; cette occasion-ci ; celle de la panne d'avant ; l'autre longueur ; un autre état ; l'occasion sans son numéro de panne.
      const done = [
        null,
        `${recoveries}:${outageNoticeOccasion(state, long)}`,
        `${recoveries - 1}:${outageNoticeOccasion(state, long)}`,
        `${recoveries}:${outageNoticeOccasion(state, !long)}`,
        `${recoveries}:${outageNoticeOccasion("down", long)}`,
        outageNoticeOccasion(state, long),
      ];
      for (const doneOccasion of done) {
        INPUTS.push({ name: `${phase} · ${state} · panne n° ${recoveries} · déjà dit : ${doneOccasion}`, input: { phase, state, recoveries, doneOccasion } });
      }
    }
  }
}

describe("message d'une panne de Jellyfin — parité", () => {
  parityCases("playback/recovery.outageNotice.cases.json", INPUTS, (input) =>
    outageNoticeOf({ phase: input.phase, state: input.state, recoveries: input.recoveries }, input.doneOccasion));
});
