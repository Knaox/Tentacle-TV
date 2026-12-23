/**
 * Parité de la mort du producteur de PrismCore avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/producer_death.rs`) — cas
 * communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { PROBE_EVERY_MS, STALL_GRACE_MS } from "./playbackRecovery";
import { decideProducerDeath, SAME_PLACE_S, shouldCheckProducer, type ProducerDeath, type ProducerStatus } from "./producerDeath";

import { parityCases } from "@tentacle-tv/core/parity";

type Check = Parameters<typeof shouldCheckProducer>[0];
type Death = Parameters<typeof decideProducerDeath>[0];
interface Input {
  check: Check;
  death: Death;
}

const T = 1_000_000;
const BOOLS = [false, true];

/** L'arrêt à la borne de la grâce, la dernière lecture à la borne de la période. */
const CHECKS: Check[] = [];
for (const prismCore of BOOLS) {
  for (const restarting of BOOLS) {
    for (const stalledSince of [null, T, T - STALL_GRACE_MS + 1, T - STALL_GRACE_MS, T - 60_000]) {
      for (const lastCheckAt of [null, T, T - PROBE_EVERY_MS + 1, T - PROBE_EVERY_MS, T - 60_000]) {
        CHECKS.push({ prismCore, now: T, stalledSince, lastCheckAt, restarting });
      }
    }
  }
}

/** Le producteur : pont absent, inconnu, vivant, mort — et la mort d'avant, ici ou ailleurs. */
const STATUSES: Array<ProducerStatus | null> = [null, { known: false, failed: false }, { known: false, failed: true }, { known: true, failed: false }, { known: true, failed: true }];
const PREVIOUS: Array<ProducerDeath | null> = [null, { gen: 1, at: 600 }, { gen: 2, at: 0 }, { gen: 3, at: 5000.5 }];
const POSITIONS = [0, 600, 604, 600 - SAME_PLACE_S, 600 + SAME_PLACE_S, 600 - SAME_PLACE_S - 1, 600 + SAME_PLACE_S + 1, 600 + SAME_PLACE_S + 0.001, 5000];
const DEATHS: Death[] = [];
for (const status of STATUSES) {
  for (const previous of PREVIOUS) {
    for (const position of POSITIONS) DEATHS.push({ status, position, previous });
  }
}

const COUNT = Math.max(CHECKS.length, DEATHS.length);
const INPUTS: Array<{ name: string; input: Input }> = [];
for (let i = 0; i < COUNT; i++) {
  const check = CHECKS[i % CHECKS.length];
  const death = DEATHS[i % DEATHS.length];
  INPUTS.push({
    name: `producteur ${i} · arrêt ${check.stalledSince}, lu ${check.lastCheckAt} · état ${JSON.stringify(death.status)} à ${death.position}, mort d'avant ${death.previous?.at ?? null}`,
    input: { check, death },
  });
}

describe("mort du producteur de PrismCore — parité", () => {
  parityCases("playback/recovery.producerDeath.cases.json", INPUTS, (input) => ({
    check: shouldCheckProducer(input.check),
    action: decideProducerDeath(input.death),
  }));
});
