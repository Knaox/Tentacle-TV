/**
 * Parité du moteur d'enchaînement avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/auto_next.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  AUTO_NEXT_IDLE, armedCountdownMs, decideAutoNext, displayedNextCountdown,
  type AutoNextConfig, type AutoNextInput, type AutoNextState,
} from "./autoNextEngine";

/** NaN et les infinis ne tiennent pas en JSON : mis à plat en chaînes, des deux côtés. */
const flat = (value: number): number | string => (Number.isFinite(value) ? value : String(value));
const flatOrNull = (value: number | null): number | string | null => (value === null ? null : flat(value));

interface Input {
  state: AutoNextState;
  input: AutoNextInput;
  config: AutoNextConfig;
  /** Remplace `elapsedMs` d'un battement : "NaN", "Infinity", "-Infinity". */
  elapsedOverride?: string;
  /** Remplace `remainingMediaMs` d'un battement. */
  remainingMediaOverride?: string;
}

const state = (over: Partial<AutoNextState>): AutoNextState => ({ ...AUTO_NEXT_IDLE, forItemId: "ep-1", ...over });
const STATES: Array<[string, AutoNextState]> = [
  ["repos, sans épisode", AUTO_NEXT_IDLE],
  ["repos", state({})],
  ["carte, décompte entier", state({ phase: "card", remainingMs: 10_000, armedMs: 10_000 })],
  ["carte, 400 ms restantes", state({ phase: "card", remainingMs: 400, armedMs: 3_500 })],
  ["carte sans minuteur", state({ phase: "card" })],
  ["affiche de fin, 3 s restantes", state({ phase: "final", remainingMs: 3_000, armedMs: 10_000 })],
  ["affiche de fin sans minuteur", state({ phase: "final" })],
  ["carte refusée", state({ dismissed: true })],
  ["affiche refusée", state({ finalDismissed: true })],
  ["les deux refusées", state({ dismissed: true, finalDismissed: true })],
  ["décompte annulé, carte", state({ phase: "card", countdownCanceled: true })],
  ["décompte annulé, repos", state({ countdownCanceled: true })],
  ["enchaîné", state({ phase: "card", chained: true })],
  ["repos avec un minuteur resté (état forgé)", state({ remainingMs: 2_000, armedMs: 5_000 })],
  ["repos avec une durée d'armement restée (état forgé)", state({ armedMs: 5_000 })],
];
const frame = (eligible: boolean, ended: boolean, elapsedMs: number, remainingMediaMs?: number): AutoNextInput =>
  ({ type: "frame", eligible, ended, elapsedMs, remainingMediaMs });
const EVENTS: Array<[string, AutoNextInput]> = [
  ["cadre hors fenêtre", frame(false, false, 1_000)],
  ["cadre éligible, 1 s", frame(true, false, 1_000)],
  ["cadre éligible, 250 ms, 4 s de média", frame(true, false, 250, 4_000)],
  ["cadre éligible, 400 ms de média", frame(true, false, 0, 400)],
  ["cadre éligible, 500 ms de média", frame(true, false, 1_000, 500)],
  ["cadre éligible, 60 s de média", frame(true, false, 400, 60_000)],
  ["cadre éligible, média restant nul", frame(true, false, 1_000, 0)],
  ["cadre éligible, écoulé négatif", frame(true, false, -5_000, 8_000)],
  ["cadre éligible, 20 s d'un coup", frame(true, false, 20_000)],
  ["fin de lecture, 1 s", frame(false, true, 1_000)],
  ["fin de lecture, éligible, 0 ms", frame(true, true, 0, 200)],
  ["fin de lecture, 20 s d'un coup", frame(false, true, 20_000)],
  ["même épisode", { type: "item", itemId: "ep-1" }],
  ["autre épisode", { type: "item", itemId: "ep-2" }],
  ["croix de la carte", { type: "dismiss" }],
  ["croix de l'affiche", { type: "dismissFinal" }],
  ["annulation du décompte", { type: "cancelCountdown" }],
  ["lire maintenant", { type: "playNow" }],
];
const CONFIGS: AutoNextConfig[] = [
  { hasNextEpisode: true, nextCountdown: true, nextAutoPlay: true },
  { hasNextEpisode: true, nextCountdown: true, nextAutoPlay: false },
  { hasNextEpisode: true, nextCountdown: false, nextAutoPlay: true },
  { hasNextEpisode: false, nextCountdown: true, nextAutoPlay: true },
  { hasNextEpisode: true, nextCountdown: true, nextAutoPlay: true, nextCountdownMs: 1_500 },
  { hasNextEpisode: true, nextCountdown: true, nextAutoPlay: true, nextCountdownMs: 60_000 },
  { hasNextEpisode: true, nextCountdown: false, nextAutoPlay: false, nextCountdownMs: 3_000 },
];

const INPUTS: ParityInput<Input>[] = [];
// Chaque état face à chaque évènement, les configurations à tour de rôle (deux pour les battements des états courants).
STATES.forEach(([stateName, from], stateIndex) => {
  EVENTS.forEach(([eventName, event], eventIndex) => {
    for (const shift of event.type === "frame" && stateIndex < 8 ? [0, 3] : [0]) {
      const config = CONFIGS[(stateIndex + eventIndex + shift) % CONFIGS.length];
      INPUTS.push({ name: `${stateName} · ${eventName} · ${JSON.stringify(config)}`, input: { state: from, input: event, config } });
    }
  });
});
// Les nombres qui ne tiennent pas en JSON : un écoulé NaN expire le décompte, un média restant infini garde le réglage.
for (const [stateName, from] of [STATES[1], STATES[2], STATES[5]]) {
  for (const elapsedOverride of ["NaN", "Infinity", "-Infinity"]) {
    INPUTS.push({ name: `${stateName} · écoulé ${elapsedOverride}`, input: { state: from, input: frame(true, false, 0, 8_000), config: CONFIGS[0], elapsedOverride } });
  }
  for (const remainingMediaOverride of ["NaN", "Infinity", "-Infinity"]) {
    INPUTS.push({ name: `${stateName} · média restant ${remainingMediaOverride}`, input: { state: from, input: frame(true, false, 1_000), config: CONFIGS[4], remainingMediaOverride } });
  }
}

const withOverrides = (input: Input): AutoNextInput => {
  if (input.input.type !== "frame") return input.input;
  return {
    ...input.input,
    ...(input.elapsedOverride === undefined ? {} : { elapsedMs: Number(input.elapsedOverride) }),
    ...(input.remainingMediaOverride === undefined ? {} : { remainingMediaMs: Number(input.remainingMediaOverride) }),
  };
};

const CONFIGURED = [10_000, 1_500, 0, 60_000, 3_333.5];
const REMAINING: Array<number | string> = [0, -1, 400, 499, 500, 501, 2_000, 4_000, 10_499, 10_500, 10_501, 120_000, "NaN", "Infinity", "-Infinity"];
const ARMED_INPUTS: ParityInput<{ configuredMs: number | string; remainingMediaMs: number | string }>[] = [];
for (const configuredMs of [...CONFIGURED, "NaN"]) {
  for (const remainingMediaMs of REMAINING) {
    ARMED_INPUTS.push({ name: `réglé ${configuredMs}, média restant ${remainingMediaMs}`, input: { configuredMs, remainingMediaMs } });
  }
}

describe("moteur d'enchaînement — parité", () => {
  parityCases("playback/segments.autoNext.cases.json", INPUTS, (input) => {
    const [next, effect] = decideAutoNext(input.state, withOverrides(input), input.config);
    return {
      state: { ...next, remainingMs: flatOrNull(next.remainingMs), armedMs: flatOrNull(next.armedMs) },
      effect,
      displayed: flatOrNull(displayedNextCountdown(next)),
      displayedBefore: displayedNextCountdown(input.state),
    };
  });

  parityCases("playback/segments.armedCountdown.cases.json", ARMED_INPUTS, (input) => ({
    armedMs: flat(armedCountdownMs(Number(input.configuredMs), Number(input.remainingMediaMs))),
  }));
});
