/**
 * Parité de l'heure de FIN d'une lecture (`playbackEndsAt`) avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/detail.rs`) : les mêmes
 * entrées, les mêmes réponses — cas communs
 * `core/parity/playback/tracking.endsAt.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaItem } from "../types/media";
import { playbackEndsAt } from "./mediaFacts";

type Item = Pick<MediaItem, "Type" | "RunTimeTicks" | "UserData">;

interface Input {
  item: Item;
  now: number;
}

const T = 10_000_000;
const TYPES: Array<string | undefined> = ["Movie", "Episode", "Series", "BoxSet", "Season", undefined];
const RUNTIMES: Array<number | undefined> = [7_314 * T, 1_500 * T, 61 * T, 60 * T + 1, 60 * T, 59 * T, 1, 0, -T, undefined, 73_140_000_001];
const POSITIONS: Array<number | undefined> = [undefined, 0, 1, 600 * T, 1_440 * T, 1_440 * T - 1, 7_254 * T, 7_313 * T, 9_000 * T, -60 * T, 12_345_678];
const NOWS = [1_794_500_000_000, 0, 1_794_500_000_000.75, -1, 8_640_000_000_000_000, 8_639_999_990_000_000];

const INPUTS: ParityInput<Input>[] = [];
for (const type of TYPES) {
  for (const runtime of RUNTIMES) {
    for (let turn = 0; turn < 4; turn++) {
      const index = INPUTS.length;
      const position = POSITIONS[(index + turn * 3) % POSITIONS.length];
      const item: Record<string, unknown> = {};
      if (type !== undefined) item.Type = type;
      if (runtime !== undefined) item.RunTimeTicks = runtime;
      if (position !== undefined) item.UserData = { PlaybackPositionTicks: position };
      else if (index % 2 === 0) item.UserData = {};
      const now = NOWS[index % NOWS.length];
      INPUTS.push({
        name: `${type ?? "sans type"}, durée ${runtime}, position ${position}, à ${now}`,
        input: { item: item as Item, now },
      });
    }
  }
}

// Un film et un épisode ordinaires : chaque position, à chaque instant.
for (const [type, runtime] of [["Movie", 7_314 * T], ["Episode", 1_500 * T], ["Movie", 73_140_000_001]] as const) {
  for (const position of POSITIONS) {
    for (const now of NOWS.slice(0, 4)) {
      const item: Record<string, unknown> = { Type: type, RunTimeTicks: runtime };
      if (position !== undefined) item.UserData = { PlaybackPositionTicks: position };
      INPUTS.push({ name: `${type} de ${runtime} ticks, position ${position}, à ${now}`, input: { item: item as Item, now } });
    }
  }
}

describe("heure de fin d'une lecture — parité", () => {
  parityCases("playback/tracking.endsAt.cases.json", INPUTS, (input) => {
    const end = playbackEndsAt(input.item, input.now);
    // Une `Date` ne tient pas en JSON telle quelle : sa valeur de temps (NaN, donc `null`, hors bornes).
    return end === null ? null : { time: end.getTime() };
  });
});
