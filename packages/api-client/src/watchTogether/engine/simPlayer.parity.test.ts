/**
 * Banc de parité du moteur de synchronisation — le LECTEUR SIMULÉ.
 *
 * Un lecteur à latences : il met du temps à charger, à démarrer, à sauter, et
 * son horloge de média peut dériver. Il implémente le port `WtPlayerPort`,
 * consigne chaque lecture et chaque commande que le moteur lui adresse (la
 * trace que le cœur Rust rejoue : `core/parity/watch_together/engine_trace…`),
 * et rapporte ses évènements comme un vrai lecteur. Son temps est le temps
 * PHYSIQUE (`performance.now()`), pas l'horloge murale de l'appareil.
 *
 * Le même modèle est écrit en Rust pour le banc de précision
 * (`core/crates/tentacle-core/src/watch_together/sim/`).
 */
import { describe, expect, it, vi } from "vitest";
import type { WtPlayerPort } from "../playerPort";

/** Une suite reproductible dans [0, 1[ (générateur congruentiel). */
export function prng(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1_664_525) + 1_013_904_223) >>> 0;
    return state / 4_294_967_296;
  };
}

export interface SimPlayerSpec {
  precision: "fine" | "coarse";
  /** Chargement du média (ms), démarrage de la lecture (ms), durée d'un saut (ms). */
  loadMs: number;
  playLatencyMs: number;
  seekLatencyMs: number;
  /** Dérive de l'horloge du média (0,0003 = +300 ppm). */
  rateSkew: number;
  /** Le lecteur se lance tout seul une fois chargé. */
  autoplay: boolean;
  /** Sans les méthodes facultatives du port (posé, chargé, saut en vol…). */
  bare?: boolean;
  /** Retard de l'évènement « pause » après une pause (1 ms par défaut ; un rendu lent : des centaines). */
  echoDelayMs?: number;
  /** Latences de démarrage successives (ms), à la place de `playLatencyMs` ; la dernière vaut ensuite. */
  playLatencies?: number[];
}

/** Ce que le lecteur rapporte au moteur. */
export interface PlayerSink {
  buffering(buffering: boolean, freezeAtSeconds?: number): void;
  playState(paused: boolean): void;
  seeked(seconds: number, explicit: boolean): void;
}

export type TraceEntry = unknown[];

export class SimPlayer {
  pos = 0;
  private at = performance.now();
  paused = true;
  moving = false;
  rate = 1;
  ready = false;
  private seeking = false;
  private startTimer: ReturnType<typeof setTimeout> | null = null;
  private seekTimer: ReturnType<typeof setTimeout> | null = null;
  private plays = 0;
  /** Le prochain évènement « lecture » se perd (le moteur ne l'apprend jamais). */
  muteNextPlaying = false;
  /** Pendant un calage, le lecteur continue d'avancer (il a encore des images). */
  private stalledMoving = false;
  readonly port: WtPlayerPort;

  constructor(readonly spec: SimPlayerSpec, private readonly log: (entry: TraceEntry) => void, private readonly sink: PlayerSink) {
    const read = <T>(method: string, value: T, arg?: number): T => {
      this.log(arg === undefined ? ["r", method, value] : ["r", method, value, arg]);
      return value;
    };
    const port: WtPlayerPort = {
      precision: spec.precision,
      play: () => { this.log(["c", "play"]); this.play(); },
      pause: () => { this.log(["c", "pause"]); this.pause(); },
      seekTo: (seconds) => { this.log(["c", "seek", seconds]); this.seek(seconds, false); },
      setRate: (rate) => { this.log(["c", "rate", rate]); this.sync(); this.rate = rate; },
      getPositionSeconds: () => read("pos", this.truePosition()),
      isPaused: () => read("paused", this.paused),
    };
    if (!spec.bare) {
      port.cancelAutoNext = () => { this.log(["c", "cancelAutoNext"]); };
      port.primeGesture = () => { this.log(["c", "prime"]); };
      port.isMediaReady = () => read("ready", this.ready);
      port.isSeeking = () => read("seeking", this.seeking);
      port.isSettledAt = (target) => read("settled", this.ready && !this.seeking && Math.abs(this.truePosition() - target) < 0.15, target);
    }
    this.port = port;
  }

  private sync(): void {
    const now = performance.now();
    if (this.moving && (this.ready || this.stalledMoving) && !this.seeking) this.pos += ((now - this.at) / 1000) * this.rate * (1 + this.spec.rateSkew);
    this.at = now;
  }

  /** La position vraie, sans rien consigner (mesure de l'écart). */
  truePosition(): number {
    this.sync();
    return this.pos;
  }

  /** Ouvre le média à `startSeconds` : prêt après `loadMs`. */
  load(startSeconds: number): void {
    this.pos = startSeconds;
    this.ready = false;
    setTimeout(() => this.becomeReady(), this.spec.loadMs);
  }

  private becomeReady(): void {
    this.sync();
    this.ready = true;
    if (this.spec.autoplay && this.paused) { this.paused = false; this.moving = true; }
    this.sink.buffering(false);
    if (this.spec.autoplay && !this.paused) this.sink.playState(false);
  }

  private play(): void {
    if (!this.paused) return;
    this.paused = false;
    const latencies = this.spec.playLatencies;
    const latency = latencies ? latencies[Math.min(this.plays, latencies.length - 1)] : this.spec.playLatencyMs;
    this.plays += 1;
    this.startTimer = setTimeout(() => {
      this.startTimer = null;
      this.sync();
      this.moving = true;
      if (this.muteNextPlaying) { this.muteNextPlaying = false; return; }
      this.sink.playState(false);
    }, latency);
  }

  private pause(): void {
    if (this.paused) return;
    this.sync();
    this.paused = true;
    this.moving = false;
    if (this.startTimer) { clearTimeout(this.startTimer); this.startTimer = null; }
    setTimeout(() => this.sink.playState(true), this.spec.echoDelayMs ?? 1);
  }

  private seek(seconds: number, explicit: boolean): void {
    this.sync();
    this.pos = seconds;
    this.seeking = true;
    if (this.seekTimer) clearTimeout(this.seekTimer);
    this.seekTimer = setTimeout(() => {
      this.seekTimer = null;
      this.seeking = false;
      this.at = performance.now();
      this.sink.seeked(this.pos, explicit);
    }, this.spec.seekLatencyMs);
  }

  // ── Les gestes de l'utilisateur et les accidents du lecteur (scénarios) ──

  userPause(): void { this.pause(); }
  /** La lecture demandée par l'utilisateur n'a pas été prise par la salle : le lecteur joue. */
  userPlay(): void { this.play(); }
  userSeek(seconds: number): void { this.seek(seconds, true); }

  /** Le lecteur repart de lui-même (une source rechargée relance la lecture). */
  selfStart(): void {
    if (!this.paused) return;
    this.sync();
    this.paused = false;
    this.moving = true;
    this.sink.playState(false);
  }

  /** Le lecteur cale `ms` millisecondes (tampon vide), puis repart. `moving` : il joue encore pendant ce temps. */
  stall(ms: number, moving = false): void {
    this.sync();
    this.stalledMoving = moving;
    this.ready = false;
    this.sink.buffering(true);
    setTimeout(() => {
      this.sync();
      this.stalledMoving = false;
      this.ready = true;
      this.sink.buffering(false);
    }, ms);
  }

  /** Un accroc : la position saute de `deltaSeconds` sans que le lecteur le dise. */
  glitch(deltaSeconds: number): void {
    this.sync();
    this.pos += deltaSeconds;
  }
}

describe("banc de parité — lecteur simulé", () => {
  it("avance à sa vitesse une fois chargé et lancé, et se fige pendant un saut", () => {
    vi.useFakeTimers();
    const reported: string[] = [];
    const player = new SimPlayer(
      { precision: "fine", loadMs: 500, playLatencyMs: 40, seekLatencyMs: 200, rateSkew: 0, autoplay: false },
      () => undefined,
      { buffering: (b) => reported.push(`buffering:${b}`), playState: (p) => reported.push(`paused:${p}`), seeked: (s) => reported.push(`seeked:${s}`) },
    );
    player.load(10);
    vi.advanceTimersByTime(500);
    player.port.play();
    vi.advanceTimersByTime(40 + 1_000);
    expect(player.truePosition()).toBeCloseTo(11, 6);
    player.port.seekTo(60);
    vi.advanceTimersByTime(200);
    expect(player.truePosition()).toBeCloseTo(60, 6);
    vi.advanceTimersByTime(500);
    expect(player.truePosition()).toBeCloseTo(60.5, 6);
    expect(reported).toEqual(["buffering:false", "paused:false", "seeked:60"]);
    vi.useRealTimers();
  });

  it("le générateur est reproductible", () => {
    const a = prng(42);
    const b = prng(42);
    expect([a(), a(), a()]).toEqual([b(), b(), b()]);
  });
});
