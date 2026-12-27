import { describe, expect, it } from "vitest";
import type { SubtitleCue } from "@tentacle-tv/core/generated/SubtitleCue";
import { cueNow } from "./cueAt";

const cue = (start: number, end: number): SubtitleCue => ({ start, end, lines: [], anchor: "bottom" });
const cues = [cue(1, 3), cue(3, 4), cue(10, 12)];

describe("la réplique du moment", () => {
  it("se dit de son début à sa fin, puis passe à la suivante", () => {
    expect(cueNow(cues, 0)).toEqual({ cue: null, until: 1 });
    expect(cueNow(cues, 1).cue).toBe(cues[0]);
    expect(cueNow(cues, 3)).toEqual({ cue: cues[1], until: 4 });
    expect(cueNow(cues, 5)).toEqual({ cue: null, until: 10 });
    expect(cueNow(cues, 12)).toEqual({ cue: null, until: null });
  });

  it("aucune piste : rien à attendre", () => {
    expect(cueNow([], 5)).toEqual({ cue: null, until: null });
  });
});
