/**
 * Parité du magasin de l'état de Jellyfin avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/jellyfin_health.rs`) : des
 * suites de messages `server:jellyfin`, l'état après chacun — cas communs
 * `core/parity/playback/`.
 */
import { describe } from "vitest";
import type { JellyfinHealthState } from "@tentacle-tv/shared";
import { getJellyfinHealth, onJellyfinHealth, receiveJellyfinHealth, resetJellyfinHealthForTests } from "./jellyfinHealth";

import { parityCases } from "@tentacle-tv/core/parity";

interface Event {
  /** L'heure locale à la réception. */
  at: number;
  state: JellyfinHealthState;
  /** L'heure du serveur où l'état a commencé. */
  since: number;
}
interface Input {
  events: Event[];
}

const STATES: JellyfinHealthState[] = ["up", "restarting", "shutting-down", "down", "starting"];

/** Un hasard REJOUABLE (mulberry32) : les mêmes suites à chaque passage. */
function seeded(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const INPUTS: Array<{ name: string; input: Input }> = [
  {
    name: "un retour compte une reprise, et une seule",
    input: { events: [{ at: 1_000_000, state: "restarting", since: 10 }, { at: 1_000_000, state: "starting", since: 20 }, { at: 1_000_000, state: "up", since: 30 }, { at: 1_000_000, state: "up", since: 30 }] },
  },
  { name: "« up » reçu à la connexion, Jellyfin déjà là", input: { events: [{ at: 1_000_000, state: "up", since: 5 }] } },
  {
    name: "la panne est datée à sa première nouvelle",
    input: { events: [{ at: 1_000_000, state: "shutting-down", since: 10 }, { at: 1_004_000, state: "down", since: 20 }] },
  },
  { name: "l'état d'origine redit : rien", input: { events: [{ at: 7, state: "up", since: 0 }, { at: 8, state: "down", since: 0 }, { at: 9, state: "down", since: 0 }] } },
];
const random = seeded(20261112);
for (let i = 0; i < 60; i++) {
  const events: Event[] = [];
  let at = 1_000_000 + Math.floor(random() * 1_000);
  let since = Math.floor(random() * 50);
  const count = 3 + Math.floor(random() * 8);
  for (let j = 0; j < count; j++) {
    at += Math.floor(random() * 20_000);
    // Une fois sur trois, le même début : le message redit, ou l'état seul qui change.
    if (random() > 0.33) since += 1 + Math.floor(random() * 5_000);
    const state = random() < 0.35 ? "up" : STATES[Math.floor(random() * STATES.length)];
    events.push({ at, state, since });
  }
  INPUTS.push({ name: `suite ${i} : ${events.map((e) => e.state).join(" → ")}`, input: { events } });
}

describe("magasin de l'état de Jellyfin — parité", () => {
  parityCases("playback/recovery.jellyfinHealth.cases.json", INPUTS, (input) => {
    let now = 0;
    let notified = false;
    resetJellyfinHealthForTests(() => now);
    onJellyfinHealth(() => { notified = true; });
    const steps = input.events.map((event) => {
      now = event.at;
      notified = false;
      receiveJellyfinHealth(event.state, event.since);
      return { health: { ...getJellyfinHealth() }, notified };
    });
    resetJellyfinHealthForTests();
    return steps;
  });
});
