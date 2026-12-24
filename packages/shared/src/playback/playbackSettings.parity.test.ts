/**
 * Parité de la normalisation des réglages de lecture avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/settings_normalize.rs`) :
 * tout ce qui vient de l'extérieur (serveur, stockage, cache d'avant) retombe
 * sur les mêmes réglages des deux côtés.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { DEFAULT_PLAYBACK_SETTINGS, normalizePlaybackSettings } from "./playbackSettings";

const INPUTS: ParityInput<unknown>[] = [];
const add = (name: string, input: unknown) => INPUTS.push({ name, input: JSON.parse(JSON.stringify(input ?? null)) });

// Ce qui n'est pas un objet, et l'objet vide.
for (const raw of [null, "texte", 42, 0, true, [], [1, 2], {}, { inconnu: 1 }]) add(`brut ${JSON.stringify(raw)}`, raw);
add("les réglages livrés", DEFAULT_PLAYBACK_SETTINGS);

// Un passage : chaque champ, valeurs saines et farfelues.
const ACTIONS = ["button", "auto", "off", "Auto", "", null, 3, undefined];
const DELAYS = [0, 5000, 30000, 30001, -1, 1234.5, 1234.4, "5000", null, undefined, 1e9];
const VISIBLE = [true, false, "true", 0, null, undefined];
for (const key of ["intro", "outro", "outroFilm", "recap", "preview"]) {
  ACTIONS.forEach((action, index) => {
    add(`${key} · action ${JSON.stringify(action)}`, {
      [key]: { action, autoDelayMs: DELAYS[index % DELAYS.length], countdownVisible: VISIBLE[index % VISIBLE.length] },
    });
  });
}
for (const delay of DELAYS) add(`délai ${JSON.stringify(delay)}`, { intro: { autoDelayMs: delay } });
for (const raw of [null, "x", [], 7]) add(`passage qui n'est pas un objet (${JSON.stringify(raw)})`, { intro: raw, outro: raw });

// L'épisode suivant.
const TARGETS = [
  { mode: "percent", value: 98 }, { mode: "percent", value: 49 }, { mode: "percent", value: 101 }, { mode: "percent", value: 97.5 },
  { mode: "seconds", value: 45 }, { mode: "seconds", value: 4 }, { mode: "seconds", value: 301 }, { mode: "seconds" },
  { mode: "minutes", value: 60 }, { value: 70 }, { mode: "seconds", value: "45" }, {}, null, "x", [], 12,
];
for (const target of TARGETS) add(`repli ${JSON.stringify(target)}`, { next: { beforeEndDefault: target } });
for (const seconds of [30, 4, 301, 0, 45.6, "30", null]) {
  add(`cache d'avant, ${JSON.stringify(seconds)} s`, { next: { nextBeforeEndSeconds: seconds } });
  add(`cache d'avant ${JSON.stringify(seconds)} s ET repli déclaré`, { next: { nextBeforeEndSeconds: seconds, beforeEndDefault: { mode: "percent", value: 90 } } });
  add(`cache d'avant ${JSON.stringify(seconds)} s et repli nul`, { next: { nextBeforeEndSeconds: seconds, beforeEndDefault: null } });
}
for (const trigger of ["outroStart", "beforeEnd", "OutroStart", "", null, 1]) add(`déclencheur ${JSON.stringify(trigger)}`, { next: { nextTrigger: trigger } });
for (const ms of [1000, 999, 60000, 60001, 10000.5, "10000", null]) add(`décompte ${JSON.stringify(ms)}`, { next: { nextCountdownMs: ms } });
for (const flag of [true, false, "false", 1, null]) {
  add(`drapeaux ${JSON.stringify(flag)}`, { next: { nextCard: flag, nextCountdown: flag, nextAutoPlay: flag, nextFinalCard: flag, beforeEndEnabled: flag } });
}
for (const raw of [null, "x", [], 7]) add(`suite qui n'est pas un objet (${JSON.stringify(raw)})`, { next: raw });

// Les règles par bibliothèque.
const RULES: unknown[] = [
  [], null, "x", {}, [{ libraryIds: ["a"], mode: "seconds", value: 30 }], [{ libraryIds: [], mode: "seconds", value: 30 }],
  [{ libraryIds: ["a", "a", "", 3, null, "b"], mode: "percent", value: 250 }], [{ libraryIds: "a", mode: "seconds", value: 30 }],
  [{ mode: "seconds", value: 30 }], [null, "x", [], { libraryIds: ["z"] }], [{ libraryIds: ["a"], mode: "bogus", value: 10 }],
  [{ libraryIds: ["a"], value: 60 }], [{ libraryIds: ["a"], mode: "seconds", value: 2 }, { libraryIds: ["b"], mode: "percent", value: 75.5 }],
  Array.from({ length: 15 }, (_, index) => ({ libraryIds: [`lib${index}`], mode: "seconds", value: 10 + index })),
];
RULES.forEach((rules, index) => add(`règles n° ${index}`, { next: { beforeEndRules: rules } }));

describe("réglages de lecture — parité", () => {
  parityCases("playback/segments.normalizeSettings.cases.json", INPUTS, (input) => normalizePlaybackSettings(input));
});
