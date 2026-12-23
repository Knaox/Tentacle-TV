/**
 * Parité des corps que le rapporteur poste à Jellyfin avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/session_bodies.rs`) —
 * cas communs `core/parity/playback/tracking.sessionBodies.cases.json`.
 *
 * Ces corps ne sont pas isolés dans une fonction : le crochet est rendu pour
 * de vrai (React, sans DOM, sans effets), et l'on relève ce qu'il DONNE à
 * `sessionPost` — le texte exact, ordre des champs compris.
 */
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { describe, vi } from "vitest";

const posts = vi.hoisted(() => ({ list: [] as Array<{ path: string; json: string }> }));

vi.mock("./useJellyfinClient", () => ({ useJellyfinClient: () => ({}) }));
vi.mock("./usePlaybackBeacons", () => ({ usePlaybackBeacons: () => undefined }));
vi.mock("../socket/sessionChannel", () => ({
  channelStart: () => false,
  channelProgress: () => false,
  channelStop: () => Promise.resolve(false),
  isChannelReporting: () => false,
  setActivePlayback: () => undefined,
  clearActivePlayback: () => undefined,
}));
vi.mock("./playbackTransport", async (original) => ({
  ...(await original<typeof import("./playbackTransport")>()),
  sessionPost: (_client: unknown, path: string, body: Record<string, unknown>) => {
    posts.list.push({ path, json: JSON.stringify(body) });
    return Promise.resolve(true);
  },
  killActiveEncoding: () => Promise.resolve(),
}));

import { usePlaybackReporting, type PlaybackReportingOptions } from "./usePlayback";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  itemId: string | null;
  mediaSourceId: string | null;
  isDirectPlay: boolean;
  isDirectStream: boolean | null;
  playSessionId: string | null;
  audioStreamIndex: number;
  subtitleStreamIndex: number | null;
  /** La position donnée au début (`reportStart`). */
  initialPositionSeconds: number | null;
  /** Le saut rapporté ensuite (`reportSeek`). */
  seekSeconds: number;
  seekPaused: boolean;
}

const ITEM_IDS: Array<string | null> = ["item1", "a1b2c3d4e5f60718293a4b5c6d7e8f90", null, ""];
const SOURCE_IDS: Array<string | null> = [null, "source9", ""];
const SESSION_IDS: Array<string | null> = ["ps1", null, ""];
const METHODS: Array<[boolean, boolean | null]> = [[true, null], [true, true], [false, true], [false, false], [false, null]];
const AUDIO = [1, 0, 2, -1];
const SUBTITLES: Array<number | null> = [null, -1, 0, 3];
const INITIAL: Array<number | null> = [null, 0, 1826, 1826.123456789, -5, 0.00000004];
const SEEKS = [0, 100, 2411.5, 7314, -3, 1e9];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const itemId of ITEM_IDS) {
  for (const mediaSourceId of SOURCE_IDS) {
    for (const playSessionId of SESSION_IDS) {
      for (const [isDirectPlay, isDirectStream] of METHODS) {
        const index = INPUTS.length;
        const input: Input = {
          itemId, mediaSourceId, isDirectPlay, isDirectStream, playSessionId,
          audioStreamIndex: AUDIO[index % AUDIO.length],
          subtitleStreamIndex: SUBTITLES[index % SUBTITLES.length],
          initialPositionSeconds: INITIAL[index % INITIAL.length],
          seekSeconds: SEEKS[index % SEEKS.length],
          seekPaused: index % 3 === 0,
        };
        INPUTS.push({ name: JSON.stringify(input), input });
      }
    }
  }
}

function bodiesOf(input: Input): { start: string | null; progress: string | null } {
  const options: PlaybackReportingOptions = {
    itemId: input.itemId ?? undefined,
    mediaSourceId: input.mediaSourceId ?? undefined,
    isDirectPlay: input.isDirectPlay,
    isDirectStream: input.isDirectStream ?? undefined,
    playSessionId: input.playSessionId ?? undefined,
    audioStreamIndex: input.audioStreamIndex,
    subtitleStreamIndex: input.subtitleStreamIndex,
  };
  let reporter: ReturnType<typeof usePlaybackReporting> | null = null;
  const Probe = (): null => {
    reporter = usePlaybackReporting(options);
    return null;
  };
  renderToString(createElement(Probe));
  const api = reporter as ReturnType<typeof usePlaybackReporting> | null;
  if (!api) throw new Error("le crochet n'a pas été rendu");
  const from = posts.list.length;
  api.reportStart(input.initialPositionSeconds ?? undefined);
  api.reportSeek(input.seekSeconds, input.seekPaused);
  const sent = posts.list.slice(from);
  // L'arrêt range le battement ; son rapport part plus tard (asynchrone), hors de ce relevé.
  void api.reportStop();
  return {
    start: sent.find((post) => post.path === "/Sessions/Playing")?.json ?? null,
    progress: sent.find((post) => post.path === "/Sessions/Playing/Progress")?.json ?? null,
  };
}

describe("corps des rapports de lecture — parité", () => {
  parityCases("playback/tracking.sessionBodies.cases.json", INPUTS, bodiesOf);
});
