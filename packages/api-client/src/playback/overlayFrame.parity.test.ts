/**
 * Parité de l'entrée de cadre de la coquille de lecture avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/overlay_frame.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { DEFAULT_PLAYBACK_SETTINGS, type PlaybackSettings, type ResolvedSegment } from "@tentacle-tv/shared";
import { buildFrameInput } from "./overlayFrame";
import type { PlaybackOverlayInput } from "./playbackOverlay.types";

import { parityCases } from "@tentacle-tv/core/parity";

/** Les sept champs que `buildFrameInput` lit de l'entrée de la coquille. */
type FrameFields = Pick<PlaybackOverlayInput, "segments" | "positionSeconds" | "hasStarted" | "isEpisode" | "hasNextEpisode" | "groupSession" | "groupSkipHeld">;
interface Input {
  player: FrameFields;
  settings: PlaybackSettings;
}

const SEGMENTS: ResolvedSegment[][] = [
  [],
  [{ type: "Intro", startMs: 0, endMs: 90_000, source: "jellyfin", endsAtMediaEnd: false, hasContentAfter: true }],
  [
    { type: "Recap", startMs: 0, endMs: 30_000, source: "chapters", endsAtMediaEnd: false, hasContentAfter: true },
    { type: "Outro", startMs: 1_300_000, endMs: 1_440_000, source: "frames", endsAtMediaEnd: true, hasContentAfter: false },
  ],
];
const SETTINGS: PlaybackSettings[] = [
  DEFAULT_PLAYBACK_SETTINGS,
  { ...DEFAULT_PLAYBACK_SETTINGS, intro: { action: "off", countdownVisible: false, autoDelayMs: 0 }, next: { ...DEFAULT_PLAYBACK_SETTINGS.next, nextCard: false } },
];
/** Des positions dont le produit par mille tombe de part et d'autre de la demie. */
const POSITIONS = [0, 0.0004, 0.0005, 0.0015, 1.0005, 1.2345, 12.3456789, 89.9995, 1_300.5, 5_400.9994, 5_400.9995, -0.0005, -0.5, -2.0015, 86_399.999];
const GROUP: Array<boolean | undefined> = [undefined, true, false];

const INPUTS: Array<{ name: string; input: Input }> = [];
POSITIONS.forEach((positionSeconds, index) => {
  // Les neuf croisements séance × retenue, à tour de rôle : trois par position.
  for (let lap = 0; lap < 3; lap++) {
    const turn = index * 3 + lap;
    const groupSession = GROUP[turn % 3];
    const groupSkipHeld = GROUP[Math.floor(turn / 3) % 3];
    INPUTS.push({
      name: `${positionSeconds} s, séance ${groupSession}, retenue ${groupSkipHeld}`,
      input: {
        player: {
          segments: SEGMENTS[turn % SEGMENTS.length], positionSeconds, hasStarted: turn % 4 !== 3,
          isEpisode: turn % 2 === 0, hasNextEpisode: turn % 5 !== 4, groupSession, groupSkipHeld,
        },
        settings: SETTINGS[turn % SETTINGS.length],
      },
    });
  }
});
// Les neuf croisements, tous, sur une position.
for (const groupSession of GROUP) {
  for (const groupSkipHeld of GROUP) {
    INPUTS.push({
      name: `séance ${groupSession} × retenue ${groupSkipHeld}`,
      input: {
        player: { segments: SEGMENTS[1], positionSeconds: 12.5, hasStarted: true, isEpisode: true, hasNextEpisode: true, groupSession, groupSkipHeld },
        settings: DEFAULT_PLAYBACK_SETTINGS,
      },
    });
  }
}

describe("entrée de cadre de la coquille — parité", () => {
  parityCases("playback/segments.overlayFrame.cases.json", INPUTS, (input) =>
    buildFrameInput(input.player as PlaybackOverlayInput, input.settings));
});
