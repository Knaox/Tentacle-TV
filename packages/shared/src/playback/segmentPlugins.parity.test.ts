/**
 * Parité des deux formats du greffon intro-skipper avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/plugins.rs`) : les mêmes
 * entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  collectDict, collectTimestamps,
  type IntroSkipperBounds, type IntroSkipperDictPayload, type IntroSkipperTimestampsPayload,
} from "./segmentPlugins";

/** Ce que voit la règle est ce que lit Rust : l'entrée passe par JSON. */
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

/** Les formes de bornes : casse, champs absents ou nuls, fin nulle ou négative, décimales. */
const BOUNDS: Array<[string, IntroSkipperBounds | null | undefined]> = [
  ["absent", undefined],
  ["nul", null],
  ["vide", {}],
  ["minuscules", { start: 10, end: 95 }],
  ["majuscules", { Start: 12, End: 96.5 }],
  ["les deux casses", { start: 1, end: 2, Start: 3, End: 4 }],
  ["début seul", { start: 30 }],
  ["fin seule", { end: 28 }],
  ["fin nulle", { start: 10, end: 0 }],
  ["fin négative", { start: 10, end: -5 }],
  ["début négatif", { start: -3, end: 40 }],
  ["minuscule nulle, majuscule posée", { start: null, end: null, Start: 7, End: 70 } as unknown as IntroSkipperBounds],
  ["fin minuscule à zéro, majuscule posée", { start: 5, end: 0, End: 70 }],
  ["décimales", { start: 85.25, end: 1_420.125 }],
  ["champs en trop", { start: 2, end: 60, episodeId: "abc", valid: true } as unknown as IntroSkipperBounds],
];

const DICT_KEYS = ["Introduction", "introduction", "Credits", "credits", "Recap", "recap", "Preview", "preview", "Commercial", "commercial"];
const TS_KEYS = ["introduction", "credits", "recap", "preview", "commercial"] as const;

interface Input {
  dict?: IntroSkipperDictPayload | null;
  timestamps?: IntroSkipperTimestampsPayload | null;
}
const INPUTS: ParityInput<Input>[] = [
  { name: "rien", input: {} },
  { name: "nuls", input: { dict: null, timestamps: null } },
  { name: "vides", input: { dict: {}, timestamps: {} } },
];
// Chaque forme sous chaque clé, seule.
for (const [boundsName, bounds] of BOUNDS) {
  DICT_KEYS.forEach((key, keyIndex) => {
    const timestampsKey = TS_KEYS[keyIndex % TS_KEYS.length];
    INPUTS.push({
      name: `${key} / ${timestampsKey} : ${boundsName}`,
      input: json({
        dict: { [key]: bounds } as IntroSkipperDictPayload,
        timestamps: { [timestampsKey]: bounds } as IntroSkipperTimestampsPayload,
      }),
    });
  });
}
// Les deux casses d'une même clé : la majuscule l'emporte, sauf nulle.
BOUNDS.forEach(([pascalName, pascal], index) => {
  const [camelName, camel] = BOUNDS[(index + 3) % BOUNDS.length];
  INPUTS.push({
    name: `Introduction ${pascalName} et introduction ${camelName}`,
    input: json({ dict: { Introduction: pascal, introduction: camel, credits: camel, Credits: pascal } as IntroSkipperDictPayload }),
  });
});
// Toutes les clés à la fois : l'ordre de sortie est celui des types, pas celui du payload.
INPUTS.push({
  name: "les cinq types, à l'envers",
  input: json({
    dict: { commercial: { start: 600, end: 630 }, Preview: { Start: 1_400, End: 1_430 }, recap: { start: 0, end: 10 }, Credits: { start: 1_320, end: 1_425 }, Introduction: { Start: 10, End: 95 }, Autre: { start: 1, end: 2 } },
    timestamps: { commercial: { start: 600, end: 630 }, preview: { start: 1_400, end: 1_430 }, recap: { start: 0, end: 28 }, credits: { start: 1_350, end: 1_440 }, introduction: { start: 30, end: 120 } },
  }),
});

describe("greffon intro-skipper — parité", () => {
  parityCases("playback/segments.plugins.cases.json", INPUTS, (input) => {
    const dict = collectDict(input.dict);
    const timestamps = collectTimestamps(input.timestamps);
    return {
      dict: dict === null ? null : [...dict.entries()],
      timestamps: timestamps === null ? null : [...timestamps.entries()],
    };
  });
});
