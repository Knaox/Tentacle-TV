/**
 * Parité de la vue d'une panne de Jellyfin avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/outage_view.rs`) : phase,
 * détecteurs muets, prochaine échéance, et le voile qui cède au lecteur —
 * cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import type { JellyfinHealthState } from "@tentacle-tv/shared";
import type { JellyfinHealth } from "../socket/jellyfinHealth";
import { LONG_OUTAGE_MS, RECOVERY_GRACE_MS, outageView, veilYieldsToPlayer, type OutagePhase } from "./jellyfinOutage";

import { parityCases } from "@tentacle-tv/core/parity";

type Veil = Parameters<typeof veilYieldsToPlayer>[0];
interface Input {
  health: JellyfinHealth;
  now: number;
  /** Absent : le défaut de la règle. */
  clockOffsetMs?: number | null;
  veil: Veil;
}

const NOW = 1_000_000;
const STATES: JellyfinHealthState[] = ["up", "restarting", "shutting-down", "down", "starting"];
const PHASES: OutagePhase[] = ["none", "outage", "long", "recovering"];

/** Le voile : lecteur ouvert ou non, la cause, la phase. */
const VEILS: Veil[] = [];
for (const playerOpen of [true, false]) {
  for (const reason of [null, "jellyfin", "backend", "device", ""]) {
    for (const phase of PHASES) VEILS.push({ playerOpen, reason, phase });
  }
}

/** Depuis quand ce lecteur sait la panne, aux bornes de « la panne dure ». */
const SEEN = [null, NOW, NOW - 1, NOW - 170_000, NOW - LONG_OUTAGE_MS + 1, NOW - LONG_OUTAGE_MS, NOW - LONG_OUTAGE_MS - 1, NOW + 5_000];
/** Le décalage d'horloge : inconnu (absent ou `null`), nul, serveur en avance, en retard. */
const OFFSETS: Array<number | null | undefined> = [undefined, null, 0, 2_000, -3_000, 0.5];
/** Le début dit par le serveur (son horloge). */
const SINCES = [0, NOW - 170_000, NOW - 178_000, NOW - 182_000, NOW + 2_000, NOW - 400_000];
/** Le dernier retour, aux bornes de la grâce. */
const RECOVERED = [null, NOW, NOW - 1, NOW - RECOVERY_GRACE_MS + 1, NOW - RECOVERY_GRACE_MS, NOW - RECOVERY_GRACE_MS - 1, NOW - 600_000, NOW + 250];

const INPUTS: Array<{ name: string; input: Input }> = [];
const push = (health: JellyfinHealth, clockOffsetMs: number | null | undefined, now = NOW) => {
  const index = INPUTS.length;
  const input: Input = { health, now, veil: VEILS[index % VEILS.length] };
  if (clockOffsetMs !== undefined) input.clockOffsetMs = clockOffsetMs;
  INPUTS.push({
    name: `${health.state} · su ${health.outageSeenAt} · depuis ${health.since} · retour ${health.recoveredAt} · décalage ${clockOffsetMs}`,
    input,
  });
};
// En panne : chaque état, chaque instant d'apprentissage, chaque décalage ; le début du serveur tourne.
for (const state of STATES.slice(1)) {
  for (const outageSeenAt of SEEN) {
    for (const clockOffsetMs of OFFSETS) {
      const index = INPUTS.length;
      push({ state, since: SINCES[index % SINCES.length], outageSeenAt, recoveries: index % 3, recoveredAt: RECOVERED[index % RECOVERED.length] }, clockOffsetMs);
    }
  }
}
// Jellyfin là : la grâce d'après-retour, puis plus rien.
for (const recoveredAt of RECOVERED) {
  for (const clockOffsetMs of OFFSETS) {
    const index = INPUTS.length;
    push({ state: "up", since: SINCES[index % SINCES.length], outageSeenAt: SEEN[index % 2], recoveries: (index % 4) + 1, recoveredAt }, clockOffsetMs);
  }
}
// La même panne vue à d'autres heures : avant de l'apprendre, bien après.
for (const now of [0, NOW - 10_000, NOW + 60_000, NOW + LONG_OUTAGE_MS, NOW + LONG_OUTAGE_MS + 0.5]) {
  for (const state of STATES) {
    push({ state, since: NOW - 5_000, outageSeenAt: state === "up" ? null : NOW, recoveries: 1, recoveredAt: NOW - 20_000 }, 1_500, now);
  }
}

describe("vue d'une panne de Jellyfin — parité", () => {
  parityCases("playback/recovery.outageView.cases.json", INPUTS, (input) => ({
    view: "clockOffsetMs" in input ? outageView(input.health, input.now, input.clockOffsetMs) : outageView(input.health, input.now),
    veil: veilYieldsToPlayer(input.veil),
  }));
});
