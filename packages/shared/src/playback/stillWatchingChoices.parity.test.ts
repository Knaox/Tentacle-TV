/**
 * Parité des choix de « Vous regardez encore ? » avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/still_watching/choices.rs`) : les
 * libellés d'une durée, de la liste ou non — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  STILL_WATCHING_AFTER_CHOICES, STILL_WATCHING_COUNTDOWN_CHOICES, stillWatchingAfterLabel, stillWatchingCountdownLabel,
} from "./stillWatchingChoices";
import { STILL_WATCHING_AFTER_CHOICES_MS, STILL_WATCHING_COUNTDOWN_CHOICES_MS } from "./stillWatchingSettings";

const HOUR = 3_600_000;

/** Les durées de la liste, puis celles qu'un serveur a pu borner hors d'elle : demies, dixièmes, bornes, zéro, négatives. */
const DURATIONS: number[] = [
  ...STILL_WATCHING_AFTER_CHOICES_MS,
  ...STILL_WATCHING_COUNTDOWN_CHOICES_MS,
  0, 1, -HOUR, -1.5 * HOUR, 900_000, 1_800_000, 2_700_000, 4_500_000, 9_000_000, 12_600_000, 21_600_000,
  HOUR * 1.5 + 1, HOUR * 1.5 - 1, HOUR + 1, HOUR - 1, HOUR * 1.25, HOUR * 1.05, HOUR * 1.049, HOUR * 0.95, HOUR * 2.45, HOUR * 2.55, 5_220_000, 5_580_000,
  5_000, 5_499, 5_500, 5_501, 120_000, 59_999, 60_001, 59_500, 59_499, 1_500, 1_499, 500, 499, 499.5, 90_000, 45_000, 12_345.5, 3_600_000.5,
  // Par pas de neuf minutes : le dixième d'heure, arrondi tantôt vers le haut, tantôt vers le bas.
  ...Array.from({ length: 20 }, (_, step) => (step + 1) * 540_000),
];

const INPUTS: ParityInput<number>[] = DURATIONS.map((ms) => ({ name: `${ms} ms`, input: ms }));

describe("choix de « Vous regardez encore ? » — parité", () => {
  parityCases("playback/stillWatching.choices.cases.json", INPUTS, (ms) => ({
    after: stillWatchingAfterLabel(ms),
    countdown: stillWatchingCountdownLabel(ms),
    afterChoices: STILL_WATCHING_AFTER_CHOICES,
    countdownChoices: STILL_WATCHING_COUNTDOWN_CHOICES,
  }));
});
