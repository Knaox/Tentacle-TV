/**
 * Parité de l'essai de « Vous regardez encore ? » avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/still_watching/trial.rs`) : vivant
 * ou éteint, ce qui lui reste, le réglage que le minuteur applique — cas
 * communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { DEFAULT_STILL_WATCHING_SETTINGS, type StillWatchingSettings } from "./stillWatchingSettings";
import {
  armStillWatchingTrial, STILL_WATCHING_TRIAL_AFTER_MS, STILL_WATCHING_TRIAL_TTL_MS, stillWatchingTrialLive,
  stillWatchingTrialRemainingMs, withStillWatchingTrial, type StillWatchingTrial,
} from "./stillWatchingTrial";

interface Input {
  settings: StillWatchingSettings;
  trial: StillWatchingTrial | null;
  now: number;
}

const T0 = 1_000_000;

/** Le réglage du compte, coupé, déjà plus court que l'essai, à sa borne, avec un autre décompte. */
const SETTINGS: StillWatchingSettings[] = [
  DEFAULT_STILL_WATCHING_SETTINGS,
  { ...DEFAULT_STILL_WATCHING_SETTINGS, enabled: false },
  { ...DEFAULT_STILL_WATCHING_SETTINGS, countdownMs: 30_000 },
  { enabled: true, afterMs: 15_000, countdownMs: 10_000 },
  { enabled: true, afterMs: STILL_WATCHING_TRIAL_AFTER_MS, countdownMs: 5_000 },
  { enabled: true, afterMs: STILL_WATCHING_TRIAL_AFTER_MS + 0.5, countdownMs: 60_000 },
  { enabled: false, afterMs: 900_000, countdownMs: 120_000 },
];
/** L'heure, vue de l'armement : avant (l'horloge recule), à l'instant, pendant, aux bornes du délai, après. */
const SINCE = [-1, 0, 1, 5_000, 60_000, STILL_WATCHING_TRIAL_TTL_MS - 1, STILL_WATCHING_TRIAL_TTL_MS - 0.5, STILL_WATCHING_TRIAL_TTL_MS, STILL_WATCHING_TRIAL_TTL_MS + 1, 86_400_000, -86_400_000];
const ARMED = [T0, 0, T0 + 0.5];

const INPUTS: ParityInput<Input>[] = [];
for (const settings of SETTINGS) {
  INPUTS.push({ name: `sans essai · ${JSON.stringify(settings)}`, input: { settings, trial: null, now: T0 } });
  for (const since of SINCE) {
    const armedAt = ARMED[INPUTS.length % ARMED.length];
    INPUTS.push({
      name: `armé à ${armedAt}, lu ${since} ms après · ${JSON.stringify(settings)}`,
      input: { settings, trial: { armedAt }, now: armedAt + since },
    });
  }
}

describe("essai de « Vous regardez encore ? » — parité", () => {
  parityCases("playback/stillWatching.trial.cases.json", INPUTS, (input) => ({
    armed: armStillWatchingTrial(input.now),
    live: stillWatchingTrialLive(input.trial, input.now),
    remainingMs: stillWatchingTrialRemainingMs(input.trial, input.now),
    settings: withStillWatchingTrial(input.settings, input.trial, input.now),
  }));
});
