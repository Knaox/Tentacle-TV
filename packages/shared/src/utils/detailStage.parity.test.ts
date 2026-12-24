/**
 * Parité de la REPRISE de la fiche (`resumeState`) avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/detail.rs`) : les mêmes
 * entrées, les mêmes réponses — cas communs
 * `core/parity/playback/tracking.resumeState.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaItem } from "../types/media";
import { resumeState } from "./detailStage";

type Item = Pick<MediaItem, "Type" | "RunTimeTicks" | "UserData">;

const HOUR = 3_600 * 10_000_000;
const TYPES: Array<string | undefined> = ["Movie", "Episode", "Series", "BoxSet", "Season", undefined, "Video"];
const RUNTIMES: Array<number | undefined> = [2 * HOUR, HOUR, 600_000_000, 600_000_001, 1, 0, -HOUR, undefined];
const FRACTIONS = [0, 0.000001, 0.25, 0.5, 0.98, 0.989999, 0.99, 0.990001, 0.994, 1, 1.5, -0.1];
const PERCENTAGES: Array<number | undefined> = [undefined, 0, 0.5, 40, 98.99, 99, 100, -3];

const INPUTS: ParityInput<Item>[] = [];
const add = (type: string | undefined, runtime: number | undefined, fraction: number): void => {
  const percentage = PERCENTAGES[INPUTS.length % PERCENTAGES.length];
  const position = Math.round((runtime && runtime > 0 ? runtime : HOUR) * fraction);
  const userData: Record<string, unknown> = { PlaybackPositionTicks: position };
  if (percentage !== undefined) userData.PlayedPercentage = percentage;
  const item: Record<string, unknown> = { UserData: userData };
  if (type !== undefined) item.Type = type;
  if (runtime !== undefined) item.RunTimeTicks = runtime;
  INPUTS.push({
    name: `${type ?? "sans type"}, durée ${runtime}, position ${position}, pourcentage ${percentage}`,
    input: item as Item,
  });
};
// Film et épisode : chaque durée à chaque avancement.
for (const type of ["Movie", "Episode"]) {
  for (const runtime of RUNTIMES) {
    for (const fraction of FRACTIONS) add(type, runtime, fraction);
  }
}
// Les autres types : chaque durée, trois avancements en tournant.
for (const type of TYPES) {
  for (const runtime of RUNTIMES) {
    for (let turn = 0; turn < 3; turn++) add(type, runtime, FRACTIONS[(INPUTS.length + turn * 5) % FRACTIONS.length]);
  }
}
// Sans `UserData`, ou sans position.
INPUTS.push({ name: "film sans UserData", input: { Type: "Movie", RunTimeTicks: HOUR } });
INPUTS.push({ name: "film au pourcentage seul, sans position", input: { Type: "Movie", UserData: { PlayedPercentage: 40 } } as unknown as Item });
INPUTS.push({ name: "rien du tout", input: {} as Item });

describe("reprise de la fiche — parité", () => {
  parityCases("playback/tracking.resumeState.cases.json", INPUTS, (input) => resumeState(input));
});
