/**
 * Parité de la machine de santé de Jellyfin avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/health/machine.rs`) : intention
 * `library.jellyfinHealthMachine` — ce qui arrive à la machine, pas à pas,
 * l'état après chaque pas et ce qu'elle prévoit ensuite.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { JellyfinHealthMachine, type ProbeVerdict } from "./jellyfinHealthMachine";

type Input =
  | { kind: "announce"; state: "restarting" | "shutting-down" }
  | { kind: "socketLost" }
  | { kind: "socketOpened" }
  | { kind: "probe"; verdict: ProbeVerdict };
interface Step { now: number; input: Input }
type Action = { kind: "none" } | { kind: "schedule"; delayMs: number } | { kind: "probeNow" } | { kind: "stop" };

/** Mène la classe d'origine avec une horloge de doublure, et dit ce qu'elle prévoit après chaque pas. */
async function drive(start: number, steps: Step[]) {
  let now = start;
  let timer: { fn: () => void; ms: number } | null = null;
  let scheduled: number | null;
  const asked: Array<(verdict: ProbeVerdict) => void> = [];
  const machine = new JellyfinHealthMachine({
    probe: () => new Promise<ProbeVerdict>((resolve) => asked.push(resolve)),
    clock: {
      now: () => now,
      setTimeout: (fn, ms) => { timer = { fn, ms }; scheduled = ms; return timer; },
      clearTimeout: () => { timer = null; },
    },
  });
  const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
  const out: Array<{ state: string; since: number; action: Action }> = [];
  for (const step of steps) {
    now = step.now;
    scheduled = null;
    const inFlightBefore = asked.length;
    let action: Action = { kind: "none" };
    if (step.input.kind === "announce") machine.announce(step.input.state);
    else if (step.input.kind === "socketLost") machine.socketLost();
    else if (step.input.kind === "socketOpened") machine.socketOpened();
    else {
      const wasProbing = timer !== null || asked.length > 0;
      // Le verdict répond à la sonde en vol ; sinon la minuterie tombe et la sonde part.
      if (asked.length === 0 && timer) { const { fn } = timer as { fn: () => void }; timer = null; fn(); }
      const resolve = asked.shift();
      resolve?.(step.input.verdict);
      await settle();
      if (wasProbing && scheduled === null) action = { kind: "stop" };
    }
    if (step.input.kind === "socketOpened" && asked.length > inFlightBefore) action = { kind: "probeNow" };
    else if (scheduled !== null) action = { kind: "schedule", delayMs: scheduled };
    out.push({ ...machine.current(), action });
  }
  machine.dispose();
  return out;
}

const T0 = 1_794_000_000_000;
const at = (ms: number, input: Input): Step => ({ now: T0 + ms, input });
const probe = (ms: number, verdict: ProbeVerdict): Step => at(ms, { kind: "probe", verdict });
const SCENARIOS: Array<{ name: string; steps: Step[] }> = [
  { name: "rien n'arrive", steps: [] },
  { name: "socket perdue, Jellyfin répond : fausse alerte", steps: [at(0, { kind: "socketLost" }), probe(10, "ok")] },
  { name: "socket perdue : un échec ne suffit pas, deux font « arrêté », puis il revient", steps: [
    at(0, { kind: "socketLost" }), probe(10, "fail"), probe(3_010, "fail"), probe(6_010, "fail"), probe(9_010, "starting"), probe(10_010, "starting"), probe(11_010, "ok")] },
  { name: "redémarrage annoncé : cru tout de suite, un « tout va bien » trop tôt ne l'est pas", steps: [
    at(0, { kind: "announce", state: "restarting" }), probe(1_000, "ok"), probe(2_000, "ok"), probe(3_000, "fail"), probe(4_000, "fail"),
    probe(5_000, "starting"), probe(6_000, "ok")] },
  { name: "redémarrage annoncé : une minute de patience avant « arrêté »", steps: [
    at(0, { kind: "announce", state: "restarting" }), probe(1_000, "fail"), probe(2_000, "fail"), probe(11_000, "fail"), probe(59_000, "fail"), probe(60_000, "fail"), probe(63_000, "ok")] },
  { name: "arrêt annoncé : « arrêté » au deuxième échec", steps: [
    at(0, { kind: "announce", state: "shutting-down" }), probe(1_000, "fail"), probe(2_000, "fail"), probe(3_000, "fail")] },
  { name: "annonce sans départ vu : cru revenu après le délai de grâce", steps: [
    at(0, { kind: "announce", state: "restarting" }), probe(1_000, "ok"), probe(9_999, "ok"), probe(10_000, "ok")] },
  { name: "la socket se rouvre pendant une panne : sonde tout de suite", steps: [
    at(0, { kind: "socketLost" }), probe(10, "fail"), probe(3_010, "fail"), at(4_000, { kind: "socketOpened" }), probe(4_050, "ok")] },
  { name: "la socket se rouvre alors que tout va bien : rien", steps: [at(0, { kind: "socketOpened" }), at(5, { kind: "socketLost" }), at(6, { kind: "socketLost" }), probe(20, "ok")] },
  { name: "une annonce pendant qu'on sonde déjà garde la sonde prévue", steps: [
    at(0, { kind: "socketLost" }), at(5, { kind: "announce", state: "shutting-down" }), probe(10, "starting"), probe(1_010, "ok"), probe(2_010, "fail"), probe(3_010, "ok")] },
  { name: "un verdict sans sonde en cours n'est pas écouté", steps: [probe(10, "fail"), probe(20, "fail")] },
];

describe("machine de santé de Jellyfin — parité", async () => {
  const driven = await Promise.all(SCENARIOS.map(async ({ name, steps }) => ({ name, input: { start: T0, steps }, expected: await drive(T0, steps) })));
  parityCases(
    "library/jellyfin-health-machine.cases.json",
    driven.map(({ name, input }): ParityInput<{ start: number; steps: Step[] }> => ({ name, input })),
    (input) => driven.find((scenario) => scenario.input === input)?.expected,
  );
});
