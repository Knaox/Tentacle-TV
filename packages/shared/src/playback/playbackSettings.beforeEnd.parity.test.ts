/**
 * Parité du seuil « avant la fin » et des réglages livrés avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/settings.rs`) : les mêmes
 * entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  BEFORE_END_DEFAULT, DEFAULT_PLAYBACK_SETTINGS, beforeEndPositionMs, resolveBeforeEnd,
  type BeforeEndRule, type BeforeEndTarget, type NextEpisodeSettings,
} from "./playbackSettings";

/** NaN et les infinis ne tiennent pas en JSON : mis à plat en chaînes, des deux côtés. */
const flat = (value: number): number | string => (Number.isFinite(value) ? value : String(value));

interface Input {
  next: NextEpisodeSettings;
  libraryId: string | null;
  /** Un nombre, ou "NaN" / "Infinity" / "-Infinity". */
  runtimeMs: number | string;
}

const TARGETS: BeforeEndTarget[] = [
  { mode: "percent", value: 98 }, { mode: "percent", value: 50 }, { mode: "percent", value: 100 }, { mode: "percent", value: 97.5 },
  { mode: "seconds", value: 45 }, { mode: "seconds", value: 5 }, { mode: "seconds", value: 300 }, { mode: "seconds", value: 1.5 },
];
const RULES: BeforeEndRule[][] = [
  [],
  [{ libraryIds: ["animés"], mode: "seconds", value: 90 }],
  [{ libraryIds: ["séries", "animés"], mode: "percent", value: 95 }, { libraryIds: ["animés"], mode: "seconds", value: 90 }],
  [{ libraryIds: [], mode: "seconds", value: 10 }, { libraryIds: ["films"], mode: "percent", value: 99 }, { libraryIds: ["séries"], mode: "seconds", value: 30 }],
];
const LIBRARIES: Array<string | null> = [null, "animés", "séries", "films", "inconnue", ""];
const RUNTIMES: Array<number | string> = [0, -1, 1, 999, 1_380_000, 1_440_000, 3_600_000, 44_999, 1_234_567.5, "NaN", "Infinity", "-Infinity"];

const INPUTS: ParityInput<Input>[] = [];
// Chaque jeu de règles face à chaque bibliothèque ; cible par défaut, durée et interrupteur à tour de rôle.
RULES.forEach((beforeEndRules, rulesIndex) => {
  LIBRARIES.forEach((libraryId, libraryIndex) => {
    for (let turn = 0; turn < 4; turn++) {
      const index = (rulesIndex * LIBRARIES.length + libraryIndex) * 4 + turn;
      const next: NextEpisodeSettings = {
        ...DEFAULT_PLAYBACK_SETTINGS.next,
        beforeEndEnabled: index % 7 !== 6,
        beforeEndDefault: TARGETS[index % TARGETS.length],
        beforeEndRules,
      };
      const runtimeMs = RUNTIMES[index % RUNTIMES.length];
      INPUTS.push({ name: `règles ${rulesIndex}, bibliothèque ${libraryId}, durée ${runtimeMs}, tour ${turn}`, input: { next, libraryId, runtimeMs } });
    }
  });
});
// Chaque cible à chaque durée, sans règle.
for (const beforeEndDefault of TARGETS) {
  for (const runtimeMs of RUNTIMES) {
    INPUTS.push({
      name: `${beforeEndDefault.mode} ${beforeEndDefault.value}, durée ${runtimeMs}`,
      input: { next: { ...DEFAULT_PLAYBACK_SETTINGS.next, beforeEndDefault }, libraryId: null, runtimeMs },
    });
  }
}

describe("réglages de lecture — parité", () => {
  parityCases("playback/segments.beforeEnd.cases.json", INPUTS, (input) => {
    const target = resolveBeforeEnd(input.next, input.libraryId);
    const positionMs = target === null ? null : beforeEndPositionMs(target, Number(input.runtimeMs));
    return { target, positionMs: positionMs === null ? null : flat(positionMs) };
  });

  parityCases("playback/segments.defaultSettings.cases.json", [{ name: "les réglages livrés", input: {} }], () => ({
    settings: DEFAULT_PLAYBACK_SETTINGS,
    beforeEndDefault: BEFORE_END_DEFAULT,
  }));
});
