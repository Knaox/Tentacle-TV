/**
 * Parité du LECTEUR d'Octave avec le cœur Rust — l'ENREGISTREUR de trace.
 *
 * Un scénario pousse des PAS dans le vrai `OctavePlayer` : un geste (`do`), ce
 * que le moteur rapporte (`engine`), la réponse d'une source demandée
 * (`resolve`), du temps qui passe (`advance`), une session reprise (`restore`),
 * un titre qui entre dans la bibliothèque (`resolved`).
 * Après chaque pas, l'enregistreur note ce qui en est SORTI, dans l'ordre : les
 * ordres au moteur, les rapports d'écoute, les sources demandées, les conseils
 * d'anticipation, ce qui a été appris ou dit — et l'état (instantané, position,
 * file) quand il a changé. Le lecteur du cœur rejoue les mêmes pas et doit
 * sortir la même chose (`octave/player/trace_tests.rs`).
 *
 * Le moteur est PASSIF (c'est l'hôte, côté cœur) : son état est le dernier qu'un pas `engine` a donné.
 * Une source demandée reste en attente tant qu'un pas `resolve` n'y répond pas.
 */
import { describe, expect, it, vi } from "vitest";
import type { AudioEnginePort, EngineEvent, EngineState, MusicResolvedEvent, PlaybackSource } from "../music";
import { OctavePlayer } from "./octavePlayer";
import { queueActions } from "./octaveQueueActions";
import { applyResolution } from "./octaveResolution";
import { restorePlayback } from "./octaveResume";
import { onPlayabilityLearned, resetLearnedPlayability, setKeptPlayabilityLookup } from "./playabilityPatch";
import { PlaybackReporter } from "./playbackReports";
import { wrapTracks } from "./queueEntries";
import { SourceCache, type ExternalRefusal, type ExternalRetry } from "./sourceCache";
import { onUnavailableTrack } from "./unavailableTrack";
import { canonical, expandTracks, fnv1a, queueDigest, trackOf, type TrackSpec } from "./octaveParityKit.parity.test";

/** Une source, en abrégé : l'adresse est `/src/<clé>`, le reste se dit s'il sort de l'ordinaire. */
export interface SourceSpec {
  origin?: PlaybackSource["origin"];
  /** La copie gardée sur l'appareil. */
  kept?: boolean;
  /** Elle expire dans tant de millisecondes (à compter de la réponse). */
  expiresIn?: number;
  durationMs?: number;
  format?: Record<string, unknown>;
}
export type Answer = { source: SourceSpec } | { retryAfterMs: number } | { refused: string } | "none" | "error";
export type Gesture = { do: string } & Record<string, unknown>;
export type Step =
  | Gesture
  | { engine: Record<string, unknown> }
  | { resolve: string; with: Answer }
  | { advance: number }
  | { resolved: Record<string, unknown> }
  | { restore: unknown; reviveSeq: number };
/** Ce qui sort d'un pas : seuls les champs qui ont quelque chose à dire y figurent. */
export type StepOut = Partial<Record<"engine" | "reports" | "asked" | "prefetch" | "played" | "learned" | "unavailable", string[]>> &
  Partial<Record<"snap" | "pos" | "queue" | "more", string>>;
export interface TraceInput {
  uidSeq: number;
  draws: number[];
  /** Le volume du moteur à la naissance du lecteur (il le reprend), s'il sort de l'ordinaire. */
  engine?: { volume: number; muted: boolean };
  steps: Step[];
}

const IDLE: EngineState = { status: "idle", trackKey: null, positionMs: 0, durationMs: null, volume: 1, muted: false, format: null, output: { deviceId: null, exclusive: false }, error: null };
const emptyLog = () => ({ engine: [], reports: [], asked: [], prefetch: [], played: [], learned: [], unavailable: [] }) as Record<"engine" | "reports" | "asked" | "prefetch" | "played" | "learned" | "unavailable", string[]>;
const isGesture = (step: Step): step is Gesture => "do" in step;
const text = (value: unknown) => (value === null || value === undefined ? "-" : String(value));
const flag = (value: boolean) => (value ? "1" : "0");
const print = (value: unknown) => (value === null || value === undefined ? "-" : fnv1a(canonical(value)));

export function sourceOf(key: string, spec: SourceSpec, now: number): PlaybackSource {
  const base = { trackKey: key, url: `/src/${key}`, origin: spec.origin ?? (key.startsWith("jf:") ? "library" : "plugin"), complete: true, sizeBytes: null };
  const rest = { durationMs: spec.durationMs ?? null, format: spec.format ?? null, replayGain: null, expiresAt: spec.expiresIn === undefined ? null : now + spec.expiresIn };
  return { ...base, ...rest, ...(spec.kept ? { kept: { userId: "u" } } : {}) } as unknown as PlaybackSource;
}

export class Recorder {
  readonly steps: Step[] = [];
  readonly out: StepOut[] = [];
  readonly uidSeq: number;
  readonly player: OctavePlayer;
  /** Les sources demandées, pas encore servies (dans l'ordre des demandes). */
  readonly waiting: { key: string; settle: (answer: Answer) => void }[] = [];
  /** Ce que le moteur tient, d'après les ordres reçus : de quoi fabriquer des évènements plausibles. */
  engineCurrent: string | null = null;
  engineNext: string | null = null;
  private log = emptyLog();
  private last: Record<string, string> = {};
  private engineState = IDLE;
  private listener: (event: EngineEvent) => void = () => {};
  private kept: Record<string, PlaybackSource> = {};
  private draw = 0;
  private readonly unsubscribe: (() => void)[] = [];

  constructor(readonly draws: number[], readonly engineStart?: { volume: number; muted: boolean }) {
    resetLearnedPlayability();
    this.engineState = { ...IDLE, ...engineStart };
    this.uidSeq = Number.parseInt((wrapTracks([trackOf("jf:probe")])[0] as { uid: string }).uid.slice(1), 36);
    // Un seul fil de tirages, comme dans le cœur : « Ajouter à la file » sans rien en cours bat sa liste par
    // `Math.random` (`createQueue` sans `random`), pas par le tirage du lecteur — le banc lui donne le même fil.
    const nextDraw = () => this.draws[this.draw++ % this.draws.length] as number;
    const random = vi.spyOn(Math, "random").mockImplementation(nextDraw);
    this.unsubscribe.push(() => random.mockRestore());
    const ask = (label: string, key: string) =>
      new Promise<PlaybackSource | ExternalRetry | ExternalRefusal | null>((resolve, reject) => {
        this.log.asked.push(label);
        this.waiting.push({
          key,
          settle: (answer) => {
            if (answer === "error") reject(new Error("source"));
            else if (answer === "none") resolve(null);
            else if ("source" in answer) resolve(sourceOf(key, answer.source, Date.now()));
            else resolve(answer as ExternalRetry | ExternalRefusal);
          },
        });
      });
    const sources = new SourceCache({
      library: (id) => ask(`lib:${id}`, `jf:${id}`) as Promise<PlaybackSource>,
      external: (track, intent) => ask(`ext:${track.key}:${intent}`, track.key),
      now: () => Date.now(),
      kept: (key) => this.kept[key] ?? null,
    });
    const reporter = new PlaybackReporter({
      library: (r) => this.log.reports.push(`${r.event}:${r.itemId}:${r.positionMs}:${text(r.completed)}`),
      externalPlayed: (track) => this.log.played.push(track.key),
      now: () => Date.now(),
    });
    this.player = new OctavePlayer({
      engine: this.engine(),
      sources,
      reporter,
      prefetchExternal: (tracks, intent) => this.log.prefetch.push(`${intent}:${tracks.map((t) => t.key).join(",")}`),
      random: nextDraw,
    });
    this.unsubscribe.push(
      onPlayabilityLearned((states) => this.log.learned.push(...states.keys())),
      onUnavailableTrack((track) => this.log.unavailable.push(text(track?.key))),
    );
  }

  private engine(): AudioEnginePort {
    const say = (line: string) => this.log.engine.push(line);
    return {
      capabilities: { engine: "html", gapless: true, exclusiveOutput: false, replayGain: false, codecs: ["flac"], hotSwap: true },
      play: (track, source, startMs = 0) => {
        this.engineCurrent = track.key;
        this.engineNext = null;
        say(`play ${track.key} ${source.url} ${startMs}${source.kept !== undefined ? " kept" : ""}`);
      },
      setNext: (track, source) => {
        this.engineNext = track?.key ?? null;
        say(`setNext ${text(track?.key)} ${text(source?.url)}${source?.kept !== undefined ? " kept" : ""}`);
      },
      pause: () => say("pause"),
      resume: () => say("resume"),
      stop: () => {
        this.engineCurrent = this.engineNext = null;
        say("stop");
      },
      seek: (positionMs) => say(`seek ${positionMs}`),
      setVolume: (volume) => say(`volume ${volume}`),
      setMuted: (muted) => say(`muted ${flag(muted)}`),
      ...{ setReplayGain: () => {}, listOutputs: async () => [], setOutput: async () => {}, dispose: () => {} },
      swapSource: (trackKey, source) => say(`swap ${trackKey} ${source.url} ${source.trackKey}${source.kept !== undefined ? " kept" : ""}`),
      getState: () => this.engineState,
      subscribe: (listener) => {
        this.listener = listener;
        return () => {};
      },
    };
  }

  /** Joue un pas, laisse tout ce qui attendait finir, et note ce qui en sort. */
  async step(step: Step): Promise<void> {
    this.steps.push(step);
    if (!isGesture(step) && "advance" in step) await vi.advanceTimersByTimeAsync(step.advance);
    else {
      this.apply(step);
      await vi.advanceTimersByTimeAsync(0);
    }
    this.out.push(this.observe());
  }

  private apply(step: Exclude<Step, { advance: number }>): void {
    if (isGesture(step)) return this.gesture(step);
    if ("engine" in step) {
      const event = (step.engine.type === "state" ? { type: "state", state: { ...IDLE, ...(step.engine.state as object) } } : step.engine) as EngineEvent;
      if (event.type === "state") this.engineState = event.state;
      if (event.type === "advanced") [this.engineCurrent, this.engineNext] = [event.toKey, null];
      return this.listener(event);
    }
    if ("resolve" in step) {
      const at = this.waiting.findIndex((w) => w.key === step.resolve);
      if (at < 0) throw new Error(`aucune source demandée pour ${step.resolve}`);
      return this.waiting.splice(at, 1)[0]?.settle(step.with);
    }
    if ("resolved" in step) {
      // Un titre hors bibliothèque a son élément Jellyfin (`music:resolved`) ; son titre s'écrit en abrégé.
      const track = typeof step.resolved.track === "string" ? trackOf(step.resolved.track) : null;
      return applyResolution(this.player, { type: "music:resolved", ...step.resolved, track } as MusicResolvedEvent);
    }
    if ("restore" in step) {
      // Les titres d'une sauvegarde s'écrivent en abrégé, comme partout dans les cas. Les `uid` d'une file refaite
      // sortent d'un compteur du module : le pas note d'où il partait (lu sur la file reprise).
      const saved = step.restore as { tracks: TrackSpec[] };
      const restored = restorePlayback(this.player, { ...saved, tracks: expandTracks(saved.tracks) });
      const first = this.player.snapshot.get().queue.items[0]?.uid ?? "r1";
      step.reviveSeq = restored ? Number.parseInt(first.slice(1), 36) - 1 : 0;
    }
  }

  private gesture(step: Gesture): void {
    const p = this.player;
    const tracks = () => expandTracks(step.tracks as TrackSpec[]);
    const actions: Record<string, () => void> = {
      playList: () => p.playList(tracks(), step.index as number, (step.contextId as string | undefined) ?? null),
      playShuffled: () => queueActions.playShuffled(p, tracks(), step.contextId as string),
      toggle: () => p.togglePlay(),
      pause: () => p.pause(),
      resume: () => p.resume(),
      next: () => p.next(),
      previous: () => p.previous(),
      seek: () => p.seek(step.positionMs as number),
      setVolume: () => p.setVolume(step.volume as number),
      toggleMute: () => p.toggleMute(),
      stop: () => p.stop(),
      clear: () => p.clear(),
      retry: () => queueActions.retry(p),
      prefetch: () => p.prefetch(tracks(), step.intent as "press"),
      kept: () => {
        const specs = step.sources as Record<string, SourceSpec>;
        this.kept = Object.fromEntries(Object.entries(specs).map(([key, spec]) => [key, sourceOf(key, { ...spec, kept: true }, Date.now())]));
        setKeptPlayabilityLookup((key) => key in this.kept);
      },
      queue: () => this.queueGesture(step.gesture as { type: string } & Record<string, unknown>),
    };
    const action = actions[step.do];
    if (!action) throw new Error(`geste inconnu : ${step.do}`);
    action();
  }

  private queueGesture(g: { type: string } & Record<string, unknown>): void {
    const p = this.player;
    const tracks = () => expandTracks(g.tracks as TrackSpec[]);
    const gestures: Record<string, () => void> = {
      cycleRepeat: () => queueActions.cycleRepeat(p),
      // Le cœur dit l'état voulu ; l'interface d'aujourd'hui bascule : c'est le même geste.
      setShuffle: () => (p.snapshot.get().queue.shuffle === g.on ? undefined : queueActions.toggleShuffle(p)),
      playNext: () => queueActions.playNext(p, tracks()),
      enqueue: () => queueActions.enqueue(p, tracks()),
      clearUserQueue: () => queueActions.clearUserQueue(p),
      remove: () => queueActions.remove(p, g.uid as string),
      move: () => queueActions.move(p, g.uid as string, g.toIndex as number),
      jumpTo: () => queueActions.jumpTo(p, g.uid as string),
      followWith: () => queueActions.followWith(p, g.uid as string, tracks(), g.contextId as string),
      extendWith: () => void queueActions.extendWith(p, g.contextId as string, tracks()),
      patchTracks: () => queueActions.patchFavorite(p, g.key as string, (g.patch as { favorite: boolean }).favorite),
    };
    const gesture = gestures[g.type];
    if (!gesture) throw new Error(`geste de file inconnu : ${g.type}`);
    gesture();
  }

  private observe(): StepOut {
    const out: StepOut = {};
    for (const [name, lines] of Object.entries(this.log)) if (lines.length > 0) out[name as "engine"] = lines;
    this.log = emptyLog();
    const s = this.player.snapshot.get();
    const pos = this.player.position.get();
    const state: Record<string, string> = {
      snap: `cur=${text(s.current?.key)} t=${print(s.current)} w=${flag(s.wantsPlay)} ph=${s.phase} d=${text(s.durationMs)} v=${s.volume} m=${flag(s.muted)} f=${print(s.format)} o=${text(s.origin)} dev=${flag(s.fromDevice)} e=${text(s.error)} n=${text(s.notice)}`,
      pos: `p=${pos.positionMs} d=${text(pos.durationMs)} r=${flag(pos.running)}`,
      queue: `c=${s.queue.cursor} n=${s.queue.items.length} h=${fnv1a(queueDigest(s.queue))}`,
      more: `next=${text(this.player.nextUid)} nd=${flag(this.player.nextFromDevice)} ra=${text(this.player.restoredAtMs)}`,
    };
    for (const [name, line] of Object.entries(state)) if (this.last[name] !== line) out[name as "snap"] = line;
    this.last = state;
    return out;
  }

  /** Fin du scénario : plus rien n'écoute, plus aucune minuterie ne reste. */
  close(): { input: TraceInput; expected: StepOut[] } {
    for (const off of this.unsubscribe) off();
    vi.clearAllTimers();
    const input: TraceInput = { uidSeq: this.uidSeq, draws: this.draws, steps: this.steps, ...(this.engineStart ? { engine: this.engineStart } : {}) };
    return { input, expected: this.out };
  }
}

describe("enregistreur de trace du lecteur d'Octave", () => {
  it("note les ordres au moteur dans l'ordre, et l'état seulement quand il change", async () => {
    vi.useFakeTimers({ now: 0 });
    const t = new Recorder([0.5]);
    await t.step({ do: "playList", tracks: ["jf:a|l", "jf:b|l"], index: 0 });
    await t.step({ resolve: "jf:a", with: { source: {} } });
    await t.step({ do: "pause" });
    const { input, expected } = t.close();
    vi.useRealTimers();
    expect([input.steps.length, expected[0]?.asked]).toEqual([3, ["lib:a"]]);
    expect(expected[0]?.engine).toBeUndefined();
    expect(expected[1]?.engine).toEqual(["play jf:a /src/jf:a 0"]);
    expect(expected[2]).toEqual({ engine: ["pause"], snap: expect.stringContaining("w=0 ph=starting") });
  });
});
