/**
 * Parité de la panne de Jellyfin avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/health/outage.rs`) : intentions
 * `library.jellyfinHealthReceived`, `outageView`, `veilYieldsToPlayer`.
 */
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { describe, expect } from "vitest";
import type { JellyfinHealthState } from "@tentacle-tv/shared";
import {
  getJellyfinHealth, receiveJellyfinHealth, resetJellyfinHealthForTests, type JellyfinHealth,
} from "../socket/jellyfinHealth";
import { outageView, veilYieldsToPlayer, type OutagePhase } from "./jellyfinOutage";


const T0 = 1_794_000_000_000;
const STATES: JellyfinHealthState[] = ["up", "restarting", "shutting-down", "down", "starting"];
const up: JellyfinHealth = { state: "up", since: 0, outageSeenAt: null, recoveries: 0, recoveredAt: null };
const down = (state: JellyfinHealthState, seenAgoMs: number, since = T0 - seenAgoMs): JellyfinHealth =>
  ({ state, since, outageSeenAt: T0 - seenAgoMs, recoveries: 1, recoveredAt: T0 - 900_000 });

const VIEWS: ParityInput<{ health: JellyfinHealth; now: number; clockOffsetMs: number | null }>[] = [
  { name: "jamais de panne", input: { health: up, now: T0, clockOffsetMs: null } },
  ...[0, 1, 14_999, 15_000, 15_001, 600_000].map((ago) => ({
    name: `revenu il y a ${ago} ms`,
    input: { health: { ...up, since: T0 - ago, recoveries: 2, recoveredAt: T0 - ago }, now: T0, clockOffsetMs: null },
  })),
  ...STATES.filter((s) => s !== "up").flatMap((state) =>
    [0, 1_000, 179_999, 180_000, 400_000].map((ago) => ({
      name: `${state} depuis ${ago} ms`,
      input: { health: down(state, ago), now: T0, clockOffsetMs: null },
    })),
  ),
  { name: "panne apprise dans le futur (horloge qui recule)", input: { health: down("down", -5_000), now: T0, clockOffsetMs: null } },
  { name: "panne sans heure d'apprentissage", input: { health: { ...down("down", 10_000), outageSeenAt: null }, now: T0, clockOffsetMs: 0 } },
  ...[-60_000, 0, 60_000].flatMap((clockOffsetMs) =>
    [1_000, 170_000].map((ago) => ({
      name: `connecté en pleine panne : dite par le serveur il y a 200 s, apprise il y a ${ago} ms, décalage ${clockOffsetMs}`,
      input: { health: down("restarting", ago, T0 - 200_000 + clockOffsetMs), now: T0, clockOffsetMs },
    })),
  ),
];

const RECEIVED: Array<{ name: string; health: JellyfinHealth; state: JellyfinHealthState; since: number }> = [
  { name: "up → up, même début : rien", health: up, state: "up", since: 0 },
  { name: "up → up, autre début", health: up, state: "up", since: 5 },
  ...STATES.filter((s) => s !== "up").map((state) => ({ name: `up → ${state}`, health: up, state, since: T0 - 2_000 })),
  { name: "panne → autre état de panne : l'heure apprise reste", health: down("shutting-down", 8_000), state: "starting" as const, since: T0 - 1_000 },
  { name: "panne → même état, même début : rien", health: down("down", 8_000), state: "down" as const, since: T0 - 8_000 },
  { name: "panne → même état, autre début", health: down("down", 8_000), state: "down" as const, since: T0 - 7_000 },
  { name: "panne → up : un retour de plus", health: down("restarting", 30_000), state: "up" as const, since: T0 - 100 },
];

const PHASES: OutagePhase[] = ["none", "outage", "long", "recovering"];

describe("panne de Jellyfin — parité", () => {
  parityCases(
    "library/jellyfin-health-received.cases.json",
    RECEIVED.map(({ name, health, state, since }) => ({ name, input: { health, state, since, now: T0 } })),
    ({ health, state, since, now }) => {
      seed(health);
      clock = now;
      const before = getJellyfinHealth();
      receiveJellyfinHealth(state, since);
      const after = getJellyfinHealth();
      return { health: after, changed: after !== before };
    },
  );
  parityCases("library/outage-view.cases.json", VIEWS, ({ health, now, clockOffsetMs }) => outageView(health, now, clockOffsetMs));
  parityCases(
    "library/veil-yields-to-player.cases.json",
    [true, false].flatMap((playerOpen) =>
      ["jellyfin", "backend", null].flatMap((reason) =>
        PHASES.map((phase) => ({ name: `lecteur ${playerOpen ? "ouvert" : "fermé"}, cause ${String(reason)}, phase ${phase}`, input: { playerOpen, reason, phase } })),
      ),
    ),
    (input) => veilYieldsToPlayer(input),
  );
});

let clock = 0;

/**
 * Amène le magasin d'origine dans l'état `target` par ses seules annonces (il
 * garde son état dans le module) : ses retours passés, puis son état courant.
 */
function seed(target: JellyfinHealth): void {
  resetJellyfinHealthForTests(() => clock);
  for (let i = 0; i < target.recoveries; i++) {
    receiveJellyfinHealth("down", -1 - i);
    clock = target.recoveredAt ?? 0;
    receiveJellyfinHealth("up", -100 - i);
  }
  clock = target.outageSeenAt ?? 0;
  receiveJellyfinHealth(target.state, target.since);
  expect(getJellyfinHealth(), "le magasin n'a pas pu être amené dans l'état du cas").toEqual(target);
}
