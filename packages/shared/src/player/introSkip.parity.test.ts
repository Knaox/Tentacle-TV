/**
 * Parité du réducteur de saut d'intro avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/intro_skip.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  countdownAllowed, decideIntroSkip, displayedCountdown, showSkipPill,
  type IntroSkipInput, type IntroSkipState,
} from "./introSkip";

/** NaN et les infinis ne tiennent pas en JSON : mis à plat en chaînes, des deux côtés. */
const flat = (value: number): number | string => (Number.isFinite(value) ? value : String(value));
const flatState = (state: IntroSkipState): unknown => {
  if (state.name === "countdown") return { name: state.name, remainingMs: flat(state.remainingMs) };
  if (state.name === "skipped") return { name: state.name, sinceMs: flat(state.sinceMs) };
  return state;
};

interface Input {
  state: IntroSkipState;
  input: IntroSkipInput;
  previousVisible: boolean;
  /** Remplace `elapsedMs` d'un battement : "NaN", "Infinity", "-Infinity". */
  elapsedOverride?: string;
  groupSession?: boolean;
}

const STATES: IntroSkipState[] = [
  { name: "idle" },
  { name: "countdown", remainingMs: 3_000 },
  { name: "countdown", remainingMs: 1_000 },
  { name: "countdown", remainingMs: 250 },
  { name: "countdown", remainingMs: 0.5 },
  { name: "dismissed" },
  { name: "skipped", sinceMs: 0 },
  { name: "skipped", sinceMs: 9_000 },
  { name: "skipped", sinceMs: 9_750.5 },
  { name: "skipped", sinceMs: 12_000 },
];
const frame = (visible: boolean, active: boolean, elapsedMs: number, delayMs?: number): IntroSkipInput =>
  ({ type: "frame", visible, active, elapsedMs, delayMs });
const EVENTS: IntroSkipInput[] = [
  frame(false, true, 1_000), frame(false, false, 0),
  frame(true, true, 1_000), frame(true, true, 250), frame(true, true, 0), frame(true, true, -500),
  frame(true, true, 999.5), frame(true, true, 5_000), frame(true, false, 1_000), frame(true, false, 0),
  frame(true, true, 1_000, 5_000), frame(true, true, 250, 0), frame(true, true, 1_000, 1_500), frame(true, false, 250, 8_000),
  { type: "dismiss" }, { type: "skipNow" },
];
const GROUPS: Array<boolean | undefined> = [undefined, false, true];

const INPUTS: ParityInput<Input>[] = [];
// Chaque état face à chaque évènement, fenêtre déjà visible ou tout juste ouverte.
for (const state of STATES) {
  for (const input of EVENTS) {
    for (const previousVisible of [true, false]) {
      const turn = INPUTS.length;
      INPUTS.push({
        name: `${JSON.stringify(state)} · ${JSON.stringify(input)} · visible avant : ${previousVisible}`,
        input: { state, input, previousVisible, groupSession: GROUPS[turn % GROUPS.length] },
      });
    }
  }
}
// Les nombres qui ne tiennent pas en JSON : aucune comparaison ne tient face à NaN.
for (const state of [STATES[1], STATES[6], STATES[0]]) {
  for (const elapsedOverride of ["NaN", "Infinity", "-Infinity"]) {
    INPUTS.push({
      name: `${JSON.stringify(state)} · écoulé ${elapsedOverride}`,
      input: { state, input: frame(true, true, 0), previousVisible: true, elapsedOverride },
    });
  }
}

describe("saut d'intro — parité", () => {
  parityCases("playback/segments.introSkip.cases.json", INPUTS, (input) => {
    const event: IntroSkipInput = input.input.type === "frame" && input.elapsedOverride !== undefined
      ? { ...input.input, elapsedMs: Number(input.elapsedOverride) }
      : input.input;
    const [next, action] = decideIntroSkip(input.state, event, input.previousVisible);
    const visible = event.type === "frame" ? event.visible : true;
    const shown = displayedCountdown(next);
    return {
      state: flatState(next),
      action,
      pill: showSkipPill(next, visible),
      pillBefore: showSkipPill(input.state, input.previousVisible),
      displayed: shown === null ? null : flat(shown),
      displayedBefore: displayedCountdown(input.state),
      allowed: countdownAllowed(input.groupSession),
    };
  });
});
