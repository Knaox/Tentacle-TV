/**
 * Parité des parts pures du report de lecture avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/reports.rs`) : les mêmes
 * entrées, les mêmes réponses — cas communs
 * `core/parity/playback/tracking.report*.cases.json`.
 *
 * Le canal et la file persistée sont remplacés par des témoins : on relève ce
 * que la règle leur DONNE (le bord, l'état à noter), pas ce qu'ils en font.
 */
import { describe, vi } from "vitest";
import type { PlaybackEventDto, PlaybackStateDto } from "@tentacle-tv/shared";

const seen = vi.hoisted(() => ({
  edges: [] as Array<{ event: string; state: unknown }>,
  live: [] as Array<{ state: unknown; edge: boolean }>,
}));

vi.mock("../socket/sessionChannel", () => ({
  isChannelReporting: () => true,
  channelProgress: (event: string, state: unknown) => {
    seen.edges.push({ event, state });
    return true;
  },
  channelStop: () => Promise.resolve(true),
}));
vi.mock("./playbackOutbox", () => ({
  notePlaybackLive: (state: unknown, edge = false) => {
    seen.live.push({ state, edge });
  },
  notePlaybackStop: () => 0,
  settlePlayback: () => undefined,
}));

import { applyPosition, channelEdge, isSeekJump, stateFromRefs, stoppedBody, type PlaybackStateRefs } from "./playbackChannelReport";

import { parityCases } from "@tentacle-tv/core/parity";

/** Les refs du rapporteur, à plat. */
interface Refs {
  itemId: string | null;
  mediaSourceId: string | null;
  playSessionId: string | null;
  playMethod: string;
  audioStreamIndex: number;
  subtitleStreamIndex: number | null;
  position: number;
  paused: boolean;
}

const toRefs = (refs: Refs): PlaybackStateRefs => ({
  itemId: { current: refs.itemId ?? undefined },
  mediaSourceId: { current: refs.mediaSourceId ?? undefined },
  playSessionId: { current: refs.playSessionId ?? undefined },
  playMethod: { current: refs.playMethod },
  audioStreamIndex: { current: refs.audioStreamIndex },
  subtitleStreamIndex: { current: refs.subtitleStreamIndex },
  position: { current: refs.position },
  paused: { current: refs.paused },
});

const BASE: Refs = {
  itemId: "item1", mediaSourceId: null, playSessionId: "ps1", playMethod: "Transcode",
  audioStreamIndex: 1, subtitleStreamIndex: null, position: 100, paused: false,
};

// ── L'état, le bord, le corps de l'arrêt ─────────────────────────────────

interface StateInput {
  refs: Refs;
  event: PlaybackEventDto;
}

const ITEM_IDS: Array<string | null> = ["item1", null, "", "a1b2c3d4e5f60718293a4b5c6d7e8f90"];
const SOURCE_IDS: Array<string | null> = [null, "source9", ""];
const SESSION_IDS: Array<string | null> = ["ps1", null, ""];
const METHODS = ["DirectPlay", "DirectStream", "Transcode"];
const SUBTITLES: Array<number | null> = [null, -1, 0, 3];
const POSITIONS = [0, 100, 1826.123456789, 0.00000004, -5, 7314, 1e9, 12.5];
const EVENTS: PlaybackEventDto[] = ["tick", "pause", "unpause", "seek", "tracks", "volume"];

const STATE_INPUTS: Array<{ name: string; input: StateInput }> = [];
for (const itemId of ITEM_IDS) {
  for (const mediaSourceId of SOURCE_IDS) {
    for (const playSessionId of SESSION_IDS) {
      for (let turn = 0; turn < 3; turn++) {
        const index = STATE_INPUTS.length;
        const refs: Refs = {
          itemId, mediaSourceId, playSessionId,
          playMethod: METHODS[index % METHODS.length],
          audioStreamIndex: [1, 0, 2, -1][index % 4],
          subtitleStreamIndex: SUBTITLES[(index + turn) % SUBTITLES.length],
          position: POSITIONS[index % POSITIONS.length],
          paused: index % 2 === 1,
        };
        STATE_INPUTS.push({ name: `refs ${JSON.stringify(refs)}`, input: { refs, event: EVENTS[index % EVENTS.length] } });
      }
    }
  }
}

// ── Le corps de l'arrêt, sur des états donnés ────────────────────────────

const STATES: PlaybackStateDto[] = [
  { itemId: "item1", playSessionId: "ps1", playMethod: "DirectPlay", positionTicks: 42, isPaused: false },
  { itemId: "item1", mediaSourceId: "source9", playMethod: "Transcode", positionTicks: 18_260_000_000, isPaused: true },
  { itemId: "item1", mediaSourceId: "", playSessionId: "", playMethod: "DirectStream", positionTicks: 0, isPaused: false },
  { itemId: "item1", mediaSourceId: "item1", playSessionId: "ps1", playMethod: "Transcode", positionTicks: 1_000_000_000, isPaused: false, audioStreamIndex: 1, subtitleStreamIndex: -1, canSeek: true },
  { itemId: "item1", playMethod: "DirectPlay", positionTicks: 12.5, isPaused: false, volumeLevel: 80, isMuted: true },
];

// ── Le saut ──────────────────────────────────────────────────────────────

interface JumpInput {
  previousSeconds: number;
  previousAt: number;
  wasPaused: boolean;
  seconds: number;
  now: number;
}
const JUMP_INPUTS: Array<{ name: string; input: JumpInput }> = [];
for (const wasPaused of [false, true]) {
  for (const elapsed of [0, 250, 1_000, 10_000, 60_000, -500]) {
    for (const drift of [0, 0.2, 2.4, 2.5, 2.500001, 2.6, 30, -2.5, -2.500001, -600]) {
      const previousSeconds = 100;
      const previousAt = 1_794_500_000_000;
      const expected = wasPaused ? previousSeconds : previousSeconds + elapsed / 1000;
      JUMP_INPUTS.push({
        name: `${wasPaused ? "en pause" : "en lecture"}, ${elapsed} ms plus tard, écart ${drift} s`,
        input: { previousSeconds, previousAt, wasPaused, seconds: expected + drift, now: previousAt + elapsed },
      });
    }
  }
}

// ── Une nouvelle position ────────────────────────────────────────────────

interface PositionInput {
  refs: Refs;
  lastUpdateAt: number;
  started: boolean;
  seconds: number;
  isPaused: boolean;
  now: number;
}
const NOW = 1_794_500_000_000;
const POSITION_INPUTS: Array<{ name: string; input: PositionInput }> = [];
for (const started of [true, false]) {
  for (const itemId of ["item1", null]) {
    for (const wasPaused of [false, true]) {
      for (const isPaused of [false, true]) {
        for (const lastUpdateAt of [0, NOW - 1_000, NOW - 10_000]) {
          for (const seconds of [100, 101, 103.4, 103.6, 110, 112.6, 700, 40]) {
            POSITION_INPUTS.push({
              name: `${started ? "commencée" : "pas commencée"}, titre ${itemId}, ${wasPaused ? "pause" : "lecture"} → ${isPaused ? "pause" : "lecture"}, dernier report ${lastUpdateAt}, position ${seconds}`,
              input: { refs: { ...BASE, itemId, paused: wasPaused }, lastUpdateAt, started, seconds, isPaused, now: NOW },
            });
          }
        }
      }
    }
  }
}

describe("report de lecture — parité", () => {
  parityCases("playback/tracking.reportState.cases.json", STATE_INPUTS, (input) => {
    const refs = toRefs(input.refs);
    const state = stateFromRefs(refs);
    seen.edges.length = 0;
    const taken = channelEdge(refs, input.event);
    return {
      state,
      // Le texte, tel qu'il part : l'ordre des champs et l'écriture des nombres en font partie.
      stateJson: state ? JSON.stringify(state) : null,
      taken,
      edge: seen.edges[0] ?? null,
      stoppedJson: state ? JSON.stringify(stoppedBody(state)) : null,
    };
  });

  parityCases("playback/tracking.reportStopped.cases.json", STATES.map((state, index) => ({ name: `état ${index}`, input: state })), (state) => ({
    body: stoppedBody(state),
    json: JSON.stringify(stoppedBody(state)),
  }));

  parityCases("playback/tracking.reportJump.cases.json", JUMP_INPUTS, (input) =>
    isSeekJump(input.previousSeconds, input.previousAt, input.wasPaused, input.seconds, input.now));

  parityCases("playback/tracking.reportPosition.cases.json", POSITION_INPUTS, (input) => {
    const refs = toRefs(input.refs);
    const lastUpdateAt = { current: input.lastUpdateAt };
    seen.edges.length = 0;
    seen.live.length = 0;
    const clock = vi.spyOn(Date, "now").mockReturnValue(input.now);
    applyPosition(refs, lastUpdateAt, input.started, input.seconds, input.isPaused);
    clock.mockRestore();
    return {
      position: refs.position.current,
      paused: refs.paused.current,
      lastUpdateAt: lastUpdateAt.current,
      edges: [...seen.edges],
      live: [...seen.live],
    };
  });
});
