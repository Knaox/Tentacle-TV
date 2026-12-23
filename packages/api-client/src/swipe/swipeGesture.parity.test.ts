/**
 * Parité du geste d'« Affiner » avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/refine/gesture.rs`) — cas communs
 * `core/parity/discovery/swipeGesture.cases.json` : le verdict d'un lâcher, la
 * force des tampons, la cible de la sortie.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { DISTANCE_THRESHOLD, STAMP_START, exitTarget, stampStrength, verdictFromDrag } from "./swipeGesture";
import type { SwipeVerdict } from "./swipeTypes";

type Input =
  | { fn: "verdictFromDrag"; dx: number; dy: number; vx: number; vy: number }
  | { fn: "stampStrength"; verdict: SwipeVerdict; dx: number; dy: number }
  | { fn: "exitTarget"; verdict: SwipeVerdict | null; width: number; from: { x: number; y: number } };

const VERDICTS: SwipeVerdict[] = ["like", "dislike", "superlike", "skip"];
const DRAGS: Array<[number, number, number, number]> = [
  [140, 10, 0, 0], [-140, -10, 0, 0], [20, -150, 0, 0], [-20, 150, 0, 0],
  [40, 0, 900, 0], [-40, 0, -900, 0], [0, -40, 0, -900], [0, 40, 0, 900],
  [10, 0, 900, 0], [0, -10, 0, -900], [0, 10, 0, 900], [60, 5, 100, 0], [0, 60, 0, -900],
  [150, -90, 0, 0], [150, 90, 0, 0], [115, 130, 0, 0], [115, -130, 0, 0], [-130, 115, 0, 0],
  [0, DISTANCE_THRESHOLD, 0, 0], [0, DISTANCE_THRESHOLD + 1, 0, 0], [0, 0, 0, 0], [100, 100, 0, 0],
  [21, 0, 651, 0], [20, 0, 651, 0], [21, 0, 650, 0],
];
const STAMPS: Array<[number, number]> = [
  [80, 10], [-80, 10], [10, -80], [10, 80], [100, 120], [0, 0], [0, STAMP_START], [0, DISTANCE_THRESHOLD],
  [0, 400], [67, 0], [-67, 3], [50, 50], [-3, -90],
];
const EXITS: Array<[SwipeVerdict | null, number, { x: number; y: number }]> = [
  ["like", 1440, { x: 120, y: -8 }], ["dislike", 1440, { x: -130, y: 12 }], ["superlike", 1440, { x: 14, y: -150 }],
  ["skip", 1440, { x: -6, y: 160 }], ["like", 375, { x: 0, y: 0 }], [null, 1440, { x: 40, y: 40 }],
];

const INPUTS: ParityInput<Input>[] = [
  ...DRAGS.map(([dx, dy, vx, vy]) => ({ name: `lâcher ${dx},${dy} à ${vx},${vy}`, input: { fn: "verdictFromDrag" as const, dx, dy, vx, vy } })),
  ...STAMPS.flatMap(([dx, dy]) =>
    VERDICTS.map((verdict) => ({ name: `tampon ${verdict} à ${dx},${dy}`, input: { fn: "stampStrength" as const, verdict, dx, dy } }))),
  ...EXITS.map(([verdict, width, from]) => ({ name: `sortie ${verdict} sur ${width}`, input: { fn: "exitTarget" as const, verdict, width, from } })),
];

describe("geste d'Affiner — parité", () => {
  parityCases("discovery/swipeGesture.cases.json", INPUTS, (input) => {
    switch (input.fn) {
      case "verdictFromDrag":
        return verdictFromDrag(input.dx, input.dy, input.vx, input.vy);
      case "stampStrength":
        return stampStrength(input.verdict, input.dx, input.dy);
      case "exitTarget":
        return exitTarget(input.verdict, input.width, input.from);
    }
  });
});
