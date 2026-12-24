/**
 * Parité de la BANNIÈRE qui tourne avec le cœur Rust (`core/crates/tentacle-core/src/library/home/billboard.rs`)
 * — cas communs `core/parity/library/billboardActivity.cases.json` (`billboardActivity`, les seize placements)
 * et `core/parity/library/billboardCycle.cases.json` (`remainingInCycle`).
 */
import { describe } from "vitest";
import { parityCases } from "@tentacle-tv/core/parity";
import { billboardActivity, type BillboardPlacement } from "./billboardActivity";
import { remainingInCycle } from "./useBillboardRotation";

const PLACEMENTS: BillboardPlacement[] = [];
for (const near of [false, true])
  for (const onScreen of [false, true])
    for (const idle of [false, true])
      for (const dataSaver of [false, true]) PLACEMENTS.push({ near, onScreen, idle, dataSaver });

interface CycleInput {
  rotateMs: number;
  cycleStartedAt: number;
  now: number;
}
const CYCLES: CycleInput[] = [
  { rotateMs: 8000, cycleStartedAt: 1000, now: 1000 },
  { rotateMs: 8000, cycleStartedAt: 1000, now: 4500 },
  { rotateMs: 8000, cycleStartedAt: 1000, now: 9000 },
  { rotateMs: 8000, cycleStartedAt: 1000, now: 9001 },
  { rotateMs: 8000, cycleStartedAt: 1000, now: 60_000 },
  { rotateMs: 8000, cycleStartedAt: 5000, now: 1000 },
  { rotateMs: 0, cycleStartedAt: 0, now: 10 },
  { rotateMs: 5000, cycleStartedAt: 0, now: 2499.5 },
];

describe("bannière — parité", () => {
  parityCases(
    "library/billboardActivity.cases.json",
    PLACEMENTS.map((input, index) => ({ name: `placement ${index + 1}`, input })),
    billboardActivity,
  );
  parityCases(
    "library/billboardCycle.cases.json",
    CYCLES.map((input, index) => ({ name: `cycle ${index + 1}`, input })),
    ({ rotateMs, cycleStartedAt, now }) => remainingInCycle(rotateMs, cycleStartedAt, now),
  );
});
