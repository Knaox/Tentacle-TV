/**
 * Parité du réglage « Vous regardez encore ? » avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/still_watching/settings.rs`) : ce
 * qu'on a lu, quel qu'il soit, rendu complet et sain — cas communs
 * `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  normalizeStillWatchingSettings, STILL_WATCHING_AFTER_MAX_MS, STILL_WATCHING_AFTER_MIN_MS,
  STILL_WATCHING_COUNTDOWN_MAX_MS, STILL_WATCHING_COUNTDOWN_MIN_MS,
} from "./stillWatchingSettings";

/** `raw` absent : `undefined` pour la règle. */
interface Input {
  raw?: unknown;
}

/** Ce qui n'est pas un objet de réglage. */
const NOT_SETTINGS: unknown[] = [null, 0, 1, "", "réglage", true, false, [], [true, 3_600_000, 30_000], {}];

const ENABLED: unknown[] = [true, false, "oui", "true", 1, 0, null];
/** Les bornes, la demie de l'arrondi, les types qui ne sont pas des nombres. */
const AFTER: unknown[] = [
  5_400_000, 3_600_000, 1, 0, -5, STILL_WATCHING_AFTER_MIN_MS, STILL_WATCHING_AFTER_MIN_MS - 0.5, STILL_WATCHING_AFTER_MIN_MS - 0.6,
  STILL_WATCHING_AFTER_MAX_MS, STILL_WATCHING_AFTER_MAX_MS + 0.4, STILL_WATCHING_AFTER_MAX_MS + 1, 1e9, 3_600_000.4, 3_600_000.5, 7_199_999.5,
  "3600000", true, null, [7_200_000], { ms: 7_200_000 },
];
const COUNTDOWN: unknown[] = [
  10_000, 30_000, 60_000, 1, 0, -1, STILL_WATCHING_COUNTDOWN_MIN_MS, STILL_WATCHING_COUNTDOWN_MIN_MS - 0.5, STILL_WATCHING_COUNTDOWN_MIN_MS - 0.51,
  STILL_WATCHING_COUNTDOWN_MAX_MS, STILL_WATCHING_COUNTDOWN_MAX_MS + 0.5, 1e9, 12_345.5, -12_345.5, "30000", false, null, [], {},
];

const INPUTS: ParityInput<Input>[] = [{ name: "rien de lu", input: {} }];
for (const raw of NOT_SETTINGS) INPUTS.push({ name: `pas un réglage : ${JSON.stringify(raw)}`, input: { raw } });
// Chaque valeur de chaque champ, les deux autres tournant ; puis le champ absent.
const COUNT = Math.max(ENABLED.length, AFTER.length, COUNTDOWN.length) * 3;
for (let i = 0; i < COUNT; i++) {
  const raw = { enabled: ENABLED[i % ENABLED.length], afterMs: AFTER[i % AFTER.length], countdownMs: COUNTDOWN[(i * 7) % COUNTDOWN.length], inconnu: i };
  INPUTS.push({ name: `réglage ${i} : ${JSON.stringify(raw)}`, input: { raw } });
}
for (const [index, enabled] of ENABLED.entries()) INPUTS.push({ name: `seul « enabled » : ${JSON.stringify(enabled)}`, input: { raw: { enabled, afterMs: AFTER[index] } } });
for (const afterMs of AFTER) INPUTS.push({ name: `seul « afterMs » : ${JSON.stringify(afterMs)}`, input: { raw: { afterMs } } });
for (const countdownMs of COUNTDOWN) INPUTS.push({ name: `seul « countdownMs » : ${JSON.stringify(countdownMs)}`, input: { raw: { countdownMs } } });

describe("réglage « Vous regardez encore ? » — parité", () => {
  parityCases("playback/stillWatching.settings.cases.json", INPUTS, (input) => normalizeStillWatchingSettings(input.raw));
});
