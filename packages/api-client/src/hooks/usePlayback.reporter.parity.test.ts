/**
 * Parité du RAPPORTEUR de lecture avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/reporter/`) : intentions
 * `playback.reportStart`, `reportPosition`, `reportSeek`, `reportStop`.
 *
 * Le crochet est rendu pour de vrai (React, sans DOM, sans effets) et mené
 * geste par geste sur une horloge de doublure ; on relève ce qu'il envoie —
 * la route et le texte exact du corps — et APRÈS QUEL GESTE : c'est ce qui dit
 * le battement (toutes les dix secondes, relancé par un saut, éteint à l'arrêt).
 * Sans canal de session ni file persistée : ce que fait un client en HTTP.
 */
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { describe, vi } from "vitest";

interface Sent { step: number; path: string; body: string }
const sent = vi.hoisted(() => ({ list: [] as Array<{ path: string; body: string }> }));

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
    sent.list.push({ path, body: JSON.stringify(body) });
    return Promise.resolve(true);
  },
  // Le vrai n'envoie rien sans session de lecture.
  killActiveEncoding: (_client: unknown, playSessionId: string | undefined) => {
    if (playSessionId) sent.list.push({ path: "/Videos/ActiveEncodings", body: playSessionId });
    return Promise.resolve();
  },
}));

import { setDataSaverActive } from "../net/dataSaver";
import { usePlaybackReporting, type PlaybackReportingOptions } from "./usePlayback";

import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";

interface Playback {
  itemId: string | null;
  mediaSourceId: string | null;
  isDirectPlay: boolean;
  isDirectStream: boolean | null;
  playSessionId: string | null;
  audioStreamIndex: number;
  subtitleStreamIndex: number | null;
  /** Rapports « bords » : un fichier local, en mode économie. */
  edgesOnly: boolean;
}

/** `seconds` nul : une position que le lecteur ne connaît pas (`NaN`, que le JSON ne porte pas). */
type Step =
  | { op: "start"; initial: number | null }
  | { op: "position"; seconds: number | null; paused: boolean }
  | { op: "seek"; seconds: number | null; paused: boolean }
  | { op: "advance"; ms: number }
  | { op: "stop" };

interface Input { playback: Playback; steps: Step[] }

const START_MS = 1_794_441_600_000;
const seconds = (value: number | null): number => value ?? Number.NaN;

async function drive({ playback, steps }: Input): Promise<Sent[]> {
  vi.useFakeTimers();
  vi.setSystemTime(START_MS);
  setDataSaverActive(playback.edgesOnly);
  const options: PlaybackReportingOptions = {
    itemId: playback.itemId ?? undefined,
    mediaSourceId: playback.mediaSourceId ?? undefined,
    isDirectPlay: playback.isDirectPlay,
    isDirectStream: playback.isDirectStream ?? undefined,
    playSessionId: playback.playSessionId ?? undefined,
    audioStreamIndex: playback.audioStreamIndex,
    subtitleStreamIndex: playback.subtitleStreamIndex,
    localPlayback: playback.edgesOnly,
  };
  let reporter: ReturnType<typeof usePlaybackReporting> | null = null;
  const Probe = (): null => {
    reporter = usePlaybackReporting(options);
    return null;
  };
  renderToString(createElement(Probe));
  const api = reporter as ReturnType<typeof usePlaybackReporting> | null;
  if (!api) throw new Error("le crochet n'a pas été rendu");
  const out: Sent[] = [];
  for (const [index, step] of steps.entries()) {
    const from = sent.list.length;
    if (step.op === "start") api.reportStart(step.initial ?? undefined);
    else if (step.op === "position") api.updatePosition(seconds(step.seconds), step.paused);
    else if (step.op === "seek") api.reportSeek(seconds(step.seconds), step.paused);
    else if (step.op === "advance") await vi.advanceTimersByTimeAsync(step.ms);
    else await api.reportStop();
    out.push(...sent.list.slice(from).map((post) => ({ step: index, ...post })));
  }
  // Le battement d'une lecture laissée en cours s'éteint avec le scénario.
  await api.reportStop();
  setDataSaverActive(false);
  vi.useRealTimers();
  return out;
}

const start = (initial: number | null = null): Step => ({ op: "start", initial });
const position = (at: number | null, paused = false): Step => ({ op: "position", seconds: at, paused });
const seek = (at: number | null, paused = false): Step => ({ op: "seek", seconds: at, paused });
const advance = (ms: number): Step => ({ op: "advance", ms });
const stop: Step = { op: "stop" };

const FILM: Playback = {
  itemId: "film", mediaSourceId: "source", isDirectPlay: true, isDirectStream: null, playSessionId: "session-1",
  audioStreamIndex: 1, subtitleStreamIndex: null, edgesOnly: false,
};
const PLAYBACKS: Array<[string, Playback]> = [
  ["lecture directe", FILM],
  ["transcodage sans source ni session", { ...FILM, mediaSourceId: null, isDirectPlay: false, playSessionId: null, audioStreamIndex: 0, subtitleStreamIndex: 3 }],
  ["remux, sous-titres coupés", { ...FILM, isDirectPlay: false, isDirectStream: true, subtitleStreamIndex: -1, playSessionId: "session-2" }],
  ["sans titre", { ...FILM, itemId: null }],
  ["sans titre ni session de lecture", { ...FILM, itemId: "", playSessionId: "" }],
  ["rapports « bords »", { ...FILM, edgesOnly: true }],
];

const SCRIPTS: Array<[string, Step[]]> = [
  ["du début à l'arrêt, une pause en route", [start(12), position(15), advance(10_000), position(20.5, true), advance(10_000), stop, advance(60_000)]],
  ["un saut part aussitôt et relance le battement", [start(), advance(6_000), seek(300), advance(9_999), advance(1), stop, stop]],
  ["trois battements d'une traite", [start(0), position(1), advance(35_000), position(36), advance(4_999), advance(1), stop]],
  ["rien ne commence deux fois, et la position survit à l'arrêt", [start(0), start(50), position(8), advance(25_000), stop, start(), advance(10_000), stop]],
  ["la position tenue avant le début est celle du début", [position(5), seek(7, true), advance(20_000), start(), advance(10_000), start(-3), stop]],
  ["sortir avant la première image", [position(2), advance(15_000), stop, advance(15_000)]],
  ["un saut en pause, puis la reprise", [start(100), position(101, true), seek(40, true), advance(10_000), position(40), seek(41.5), advance(10_000), stop]],
  ["des positions que le lecteur ne connaît pas", [start(), position(null), advance(10_000), seek(null), position(-4), advance(10_000), stop]],
  ["une position au-delà du début donné", [start(1826.123456789), advance(9_999), position(1836.1), advance(1), seek(7_314, true), advance(30_000), stop]],
  ["relancer après l'arrêt, sauter, arrêter", [start(3), stop, start(9), seek(12), advance(10_000), stop, advance(10_000)]],
];

const CASES: ParityInput<Input>[] = PLAYBACKS.flatMap(([playbackName, playback]) =>
  SCRIPTS.map(([scriptName, steps]) => ({ name: `${playbackName} — ${scriptName}`, input: { playback, steps } })));

describe("rapporteur de lecture — parité", async () => {
  const driven = new Map<Input, Sent[]>();
  for (const { input } of CASES) driven.set(input, await drive(input));
  parityCases("playback/tracking.reporter.cases.json", CASES, (input) => driven.get(input));
});
