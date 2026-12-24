/**
 * Parité du portillon des erreurs pendant une panne avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/outage_gate.rs`) : des
 * SUITES d'évènements (états de Jellyfin, erreurs, retours, images arrêtées,
 * réponses du moteur), et ce que chacun fait — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { RETURN_STALL_MS, RETURN_WATCH_MS, type JellyfinHealthState } from "@tentacle-tv/shared";
import { createOutageGate } from "./outageGate";

import { parityCases } from "@tentacle-tv/core/parity";

type Event =
  | { t: "state"; state: JellyfinHealthState }
  | { t: "advance"; ms: number }
  | { t: "report" }
  | { t: "recovered" }
  | { t: "stalled"; on: boolean }
  /** La réponse du moteur à sa n-ième vérification ; `null` : elle échoue. */
  | { t: "answer"; index: number; lost: boolean | null }
  | { t: "started"; on: boolean }
  | { t: "dispose" };
/** Ce que le moteur sait dire de son flux : rien, tout de suite, ou plus tard (une promesse). */
type StreamMode = "none" | "true" | "false" | "later";
interface Input {
  started: boolean;
  streamLost: StreamMode;
  events: Event[];
}
interface Step {
  effects: string[];
  logs: string[];
  /** L'échéance de la minuterie armée après l'évènement. */
  wakeAt: number | null;
}

/** Le banc de `outageGate.test.ts`, une trace par évènement ; la promesse du moteur se résout à la demande. */
function play(input: Input): Step[] {
  let state: JellyfinHealthState = "up";
  let started = input.started;
  let clock = 0;
  let timers: Array<{ at: number; run: () => void; live: boolean }> = [];
  let effects: string[] = [];
  let logs: string[] = [];
  const pending: Array<{ ok: (lost: boolean) => void; fail: () => void } | null> = [];
  const later = (): Promise<boolean> =>
    ({ then: (ok: (lost: boolean) => void, fail: () => void) => { pending.push({ ok, fail }); } }) as unknown as Promise<boolean>;
  const streamLost = input.streamLost === "none" ? undefined : input.streamLost === "later" ? later : () => input.streamLost === "true";
  const gate = createOutageGate<string>({
    state: () => state,
    started: () => started,
    reopen: () => effects.push("rouvre"),
    diagnose: () => effects.push("diagnostic"),
    streamLost,
    now: () => clock,
    schedule: (run, ms) => {
      const timer = { at: clock + ms, run, live: true };
      timers.push(timer);
      return () => { timer.live = false; };
    },
    log: (line) => logs.push(line),
  });
  return input.events.map((event) => {
    effects = [];
    logs = [];
    if (event.t === "state") state = event.state;
    else if (event.t === "started") started = event.on;
    else if (event.t === "advance") {
      clock += event.ms;
      const due = timers.filter((t) => t.live && t.at <= clock);
      timers = timers.filter((t) => !due.includes(t));
      for (const t of due) { t.live = false; t.run(); }
    } else if (event.t === "report") gate.report("erreur");
    else if (event.t === "recovered") gate.recovered();
    else if (event.t === "stalled") gate.stalled(event.on);
    else if (event.t === "dispose") gate.dispose();
    else {
      const waiting = pending[event.index];
      if (waiting) {
        pending[event.index] = null;
        if (event.lost === null) waiting.fail();
        else waiting.ok(event.lost);
      }
    }
    return { effects, logs, wakeAt: timers.find((t) => t.live)?.at ?? null };
  });
}

const state = (s: JellyfinHealthState): Event => ({ t: "state", state: s });
const advance = (ms: number): Event => ({ t: "advance", ms });
const stalled = (on: boolean): Event => ({ t: "stalled", on });
const report: Event = { t: "report" };
const recovered: Event = { t: "recovered" };
const answer = (index: number, lost: boolean | null): Event => ({ t: "answer", index, lost });

/** Les quatorze cas de `outageGate.test.ts`, tels quels. */
const SCRIPTED: Array<{ name: string; input: Input }> = [
  { name: "hors panne : chaque erreur suit son chemin ordinaire", input: { started: true, streamLost: "none", events: [report] } },
  { name: "retour transparent", input: { started: true, streamLost: "none", events: [state("restarting"), advance(8000), state("up"), recovered, advance(RETURN_WATCH_MS)] } },
  { name: "panne : erreurs tues, flux rouvert au retour", input: { started: true, streamLost: "none", events: [state("down"), report, report, state("up"), recovered] } },
  { name: "lecture pas encore démarrée : rouverte au retour", input: { started: false, streamLost: "none", events: [state("down"), state("up"), recovered] } },
  { name: "après le retour : la première erreur rouvre, la suivante est diagnostiquée", input: { started: true, streamLost: "none", events: [recovered, advance(60_000), report, report] } },
  { name: "passé la fenêtre, une erreur est un vrai problème", input: { started: true, streamLost: "none", events: [recovered, advance(RETURN_WATCH_MS), report] } },
  {
    name: "image arrêtée : RETURN_STALL_MS pour se reconnecter, une réouverture par retour",
    input: { started: true, streamLost: "none", events: [recovered, advance(20_000), stalled(true), advance(RETURN_STALL_MS - 1), stalled(false), advance(RETURN_STALL_MS), stalled(true), advance(RETURN_STALL_MS), stalled(false), stalled(true), advance(RETURN_STALL_MS * 2)] },
  },
  { name: "arrêtée pendant la panne : le délai court depuis le retour", input: { started: true, streamLost: "none", events: [state("down"), stalled(true), advance(30_000), state("up"), recovered, advance(RETURN_STALL_MS - 1), advance(1)] } },
  { name: "chaque retour réarme une réouverture", input: { started: true, streamLost: "none", events: [recovered, report, recovered, report] } },
  {
    name: "2e panne pendant la fenêtre : rien avant son retour",
    input: { started: true, streamLost: "none", events: [recovered, advance(40_000), state("down"), stalled(true), advance(RETURN_STALL_MS * 4), report, state("up"), recovered, advance(RETURN_STALL_MS * 2)] },
  },
  { name: "image arrêtée quand la panne recommence : la minuterie ne rouvre rien", input: { started: true, streamLost: "none", events: [recovered, stalled(true), state("restarting"), advance(RETURN_STALL_MS)] } },
  { name: "le moteur a perdu son flux sans erreur : rouvert au retour", input: { started: true, streamLost: "true", events: [state("down"), state("up"), recovered] } },
  { name: "la vérification du moteur répond plus tard", input: { started: true, streamLost: "later", events: [recovered, answer(0, true)] } },
  { name: "la réponse du moteur devancée par une autre panne", input: { started: true, streamLost: "later", events: [recovered, state("down"), report, answer(0, true)] } },
  { name: "flux intact selon le moteur : lecture gardée", input: { started: true, streamLost: "later", events: [recovered, answer(0, false), advance(RETURN_WATCH_MS)] } },
  { name: "la vérification du moteur échoue : lecture gardée, image arrêtée surveillée", input: { started: true, streamLost: "later", events: [stalled(true), recovered, answer(0, null), advance(RETURN_STALL_MS)] } },
  { name: "deux retours, deux vérifications : seule la dernière compte", input: { started: true, streamLost: "later", events: [recovered, advance(10), recovered, answer(0, true), answer(1, true), answer(1, false)] } },
  { name: "fermé : plus de minuterie", input: { started: true, streamLost: "none", events: [recovered, stalled(true), { t: "dispose" }, advance(RETURN_STALL_MS * 2)] } },
];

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

const STATES: JellyfinHealthState[] = ["up", "up", "restarting", "shutting-down", "down", "starting"];
const STEPS_MS = [0, 1, 999, RETURN_STALL_MS - 1, RETURN_STALL_MS, RETURN_STALL_MS + 1, 20_000, 60_000, RETURN_WATCH_MS - RETURN_STALL_MS, RETURN_WATCH_MS - 1, RETURN_WATCH_MS, 2.5];
const MODES: StreamMode[] = ["none", "true", "false", "later"];

const RANDOM: Array<{ name: string; input: Input }> = [];
const random = seeded(20261112);
const pick = <T,>(list: readonly T[]): T => list[Math.floor(random() * list.length)];
for (let i = 0; i < 160; i++) {
  const streamLost = MODES[i % MODES.length];
  const events: Event[] = [];
  let asked = 0;
  const count = 5 + Math.floor(random() * 8);
  for (let j = 0; j < count; j++) {
    const roll = random();
    if (roll < 0.2) events.push(advance(pick(STEPS_MS)));
    else if (roll < 0.36) events.push(state(pick(STATES)));
    else if (roll < 0.5) events.push(report);
    else if (roll < 0.7) {
      // Un retour suit d'ordinaire l'état « up » — pas toujours : le message peut devancer l'état lu.
      if (random() < 0.8) events.push(state("up"));
      events.push(recovered);
      asked += 1;
    } else if (roll < 0.8) events.push(stalled(random() < 0.7));
    // L'image arrêtée qu'on laisse (ou non) atteindre son échéance.
    else if (roll < 0.88) events.push(stalled(true), advance(pick([RETURN_STALL_MS - 1, RETURN_STALL_MS, RETURN_STALL_MS + 1, 20_000])));
    else if (roll < 0.95 && streamLost === "later") events.push(answer(Math.floor(random() * (asked + 1)), pick([true, false, false, null])));
    else if (roll < 0.98) events.push({ t: "started", on: random() < 0.8 });
    else events.push({ t: "dispose" });
  }
  RANDOM.push({ name: `suite ${i} (moteur : ${streamLost})`, input: { started: random() < 0.85, streamLost, events } });
}

describe("portillon des erreurs pendant une panne — parité", () => {
  parityCases("playback/recovery.outageGate.cases.json", [...SCRIPTED, ...RANDOM], play);
});
