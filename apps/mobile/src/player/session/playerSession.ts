/**
 * LA SÉANCE DE LECTURE vue de l'app. Le moteur en décide tout (`core/…/playback/session`) ; ici : l'ouvrir, tenir ce qu'il
 * dit à l'écran, remettre ses ordres au lecteur en place, lui raconter ce que fait celui-ci. Aucune règle.
 *
 * Une séance vit plus longtemps que l'écran qui la montre : d'un épisode à l'autre, le même objet ferme un titre et ouvre
 * le suivant — dans cet ordre, pour que « Vous regardez encore ? » garde son compte.
 */
import type { CoreDoor, CoreEvent, Intent } from "@tentacle-tv/core";
import type { PlayerExit } from "@tentacle-tv/core/generated/PlayerExit";
import type { PlayerGesture } from "@tentacle-tv/core/generated/PlayerGesture";
import type { PlayerOrder } from "@tentacle-tv/core/generated/PlayerOrder";
import type { PlayerSessionNews } from "@tentacle-tv/core/generated/PlayerSessionNews";
import type { PlayerSessionReading } from "@tentacle-tv/core/generated/PlayerSessionReading";
import type { PlayerSetup } from "@tentacle-tv/core/generated/PlayerSetup";
import type { PlayerTarget } from "@tentacle-tv/core/generated/PlayerTarget";
import type { PlaybackOverlayEffect } from "@tentacle-tv/core/generated/PlaybackOverlayEffect";
import type { SurfaceHandle } from "../engine/surface";
import { FilmClock } from "./clock";
import { Teller } from "./teller";
import { CLOSED, type SessionView } from "./sessionView";

type Ask = <I extends Intent>(door: CoreDoor, intent: I) => Promise<{ ok: boolean; data?: unknown; code?: string }>;

export interface SessionPorts {
  /** La porte du moteur, une fois son démarrage tranché ; `null` : il n'y en a pas. */
  door: () => Promise<CoreDoor | null>;
  ask: Ask;
  /** Où l'app doit aller. */
  leave: (to: PlayerExit) => void;
  /** Ce que la salle de « Regarder ensemble » doit entendre. */
  tellRoom: (effect: PlaybackOverlayEffect) => void;
}

export class PlayerSession {
  readonly clock = new FilmClock();
  readonly teller = new Teller((report) => this.ask({ domain: "playback", type: "sessionReport", session: this.id ?? 0, report }));
  private view: SessionView = CLOSED;
  private readonly listeners = new Set<() => void>();
  private door: CoreDoor | null = null;
  private unsubscribe: (() => void) | null = null;
  private id: number | null = null;
  /** Chaque ouverture demandée ; une réponse d'une demande dépassée s'écarte. */
  private asked = 0;
  /** Les nouvelles arrivent parfois avant le numéro de leur séance. */
  private early = new Map<number, PlayerSessionNews[]>();
  private surface: SurfaceHandle | null = null;
  /** Les ordres d'une ouverture que le lecteur n'a pas encore prise. */
  private waiting: PlayerOrder[] = [];
  private taken = 0;
  private seeking = false;
  private landed: ((seconds: number) => void) | null = null;

  constructor(private readonly ports: SessionPorts) {
    this.teller.onEdge = (facts) => {
      const started = this.view.started || facts.started;
      const ended = facts.phase === "ended";
      const { started: ready, buffering } = facts;
      const opening = this.view.opening && !started;
      this.clock.set({ running: this.moves({}) });
      const { view } = this;
      if (started !== view.started || ready !== view.ready || buffering !== view.buffering || ended !== view.ended) {
        this.show({ started, ready, buffering, ended, opening });
      }
      if (this.seeking && !facts.seeking) this.landed?.(this.clock.read().position);
      this.seeking = facts.seeking;
    };
  }

  read = (): SessionView => this.view;

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => { this.listeners.delete(listener); };
  };

  /** Ouvre un titre à la place de celui d'avant. */
  async open(target: PlayerTarget, setup: PlayerSetup): Promise<void> {
    this.close();
    const asked = ++this.asked;
    this.show({ ...CLOSED, opening: true });
    this.clock.reset();
    const door = this.door ?? await this.ports.door();
    if (asked !== this.asked) return;
    if (!door) return this.show({ opening: false, dead: true });
    this.door = door;
    this.unsubscribe ??= door.subscribe((event) => this.hear(event));
    const reply = await this.ports.ask(door, { domain: "playback", type: "openSession", target, setup });
    const session = reply.ok ? (reply.data as { session: number }).session : null;
    if (asked !== this.asked) {
      if (session !== null) void this.ports.ask(door, { domain: "playback", type: "closeSession", session });
      return;
    }
    if (session === null) return this.show({ opening: false, dead: true });
    this.id = session;
    const early = this.early.get(session) ?? [];
    this.early.clear();
    for (const news of early) this.take(news);
  }

  /** Ferme le titre ; tout ce qui restait à dire part. Rend la main quand Jellyfin a tout reçu. */
  close(): Promise<unknown> {
    const told = this.hangUp();
    if (this.view !== CLOSED) this.show(CLOSED);
    return told;
  }

  /**
   * On quitte l'écran : la séance se ferme et le film s'arrête MAINTENANT ; son image et les commandes restent telles quelles
   * le temps que la page s'en aille. Les vider ici montrait un écran noir et des commandes sans titre avant le départ.
   */
  fold(): Promise<unknown> {
    if (this.view.closing) return Promise.resolve();
    if (this.view === CLOSED) return this.end();
    const told = this.hangUp();
    this.clock.set({ running: false });
    this.show({ closing: true });
    this.unsubscribe?.();
    this.unsubscribe = null;
    return told;
  }

  private hangUp(): Promise<unknown> {
    this.asked += 1;
    const { door, id } = this;
    this.teller.close();
    this.id = null;
    this.early.clear();
    this.waiting = [];
    if (!door || id === null) return Promise.resolve();
    return this.ports.ask(door, { domain: "playback", type: "closeSession", session: id });
  }

  /** L'écran s'en va pour de bon. */
  end(): Promise<unknown> {
    const closing = this.close();
    this.unsubscribe?.();
    this.unsubscribe = null;
    return closing;
  }

  gesture(gesture: PlayerGesture): void {
    if (this.id !== null) this.ask({ domain: "playback", type: "sessionGesture", session: this.id, gesture });
  }

  /** Lecture et pause : le lecteur les fait, puis les raconte. */
  setPaused(paused: boolean): void {
    if (this.view.paused === paused || this.view.closing) return;
    this.show({ paused });
    this.clock.set({ running: this.moves({ paused }) });
    this.teller.tell(this.load, { paused }, { kind: "pauseChanged" });
  }

  /** Qui veut savoir qu'un saut est posé, et où (temps du film) ; rend de quoi ne plus l'entendre. */
  onLanded(hear: (seconds: number) => void): () => void {
    this.landed = hear;
    return () => { if (this.landed === hear) this.landed = null; };
  }

  setRate(rate: number): void {
    if (this.view.rate !== rate) this.show({ rate });
  }

  /** Au temps du film. */
  seekTo(seconds: number): void {
    this.gesture({ kind: "seek", request: { to: seconds } });
  }

  seekBy(delta: number): void {
    this.gesture({ kind: "seek", request: { by: delta } });
  }

  dropNotice(): void {
    if (this.view.notice) this.show({ notice: null });
  }

  /** Android gèle le JavaScript derrière l'app : au retour, tout ce qui vaut encore se relit. */
  async reread(): Promise<void> {
    const { door, id } = this;
    if (!door || id === null) return;
    const reply = await this.ports.ask(door, { domain: "playback", type: "readSession", session: id });
    if (!reply.ok || id !== this.id) return;
    const { item, state, load, overlay, presence } = reply.data as PlayerSessionReading;
    this.show({ item, state, overlay, presence });
    if (load && load.load !== this.view.load?.load) this.obey({ kind: "load", load });
  }

  // ── Le lecteur en place ──

  attach = (surface: SurfaceHandle | null): void => {
    this.surface = surface;
  };

  currentSurface(): SurfaceHandle | null {
    return this.surface;
  }

  /** Le lecteur a pris cette ouverture : les ordres qui l'attendaient partent. */
  tookLoad(load: number): void {
    this.taken = load;
    if (load !== this.load) return;
    const orders = this.waiting;
    this.waiting = [];
    for (const order of orders) this.relay(order);
  }

  /** Où en est le lecteur, à SON temps ; le film a le sien. */
  progressed = (positionSeconds: number, bufferedSeconds: number): void => {
    const offset = this.view.load?.offsetSeconds ?? 0;
    this.clock.set({ position: positionSeconds + offset, buffered: Math.max(0, bufferedSeconds) + offset, running: this.moves({}) });
  };

  /**
   * Le lecteur s'est arrêté ou a repris sans qu'on le lui demande : écran verrouillé, casque, appel, télécommande de la
   * télé. Une REPRISE prouve que quelqu'un est là ; un arrêt, non (un appel, un casque débranché).
   */
  heardPaused = (paused: boolean): void => {
    if (this.view.paused === paused) return;
    this.setPaused(paused);
    if (!paused) this.gesture({ kind: "presence" });
  };

  private get load(): number {
    return this.view.load?.load ?? 0;
  }

  private moves(change: { paused?: boolean }): boolean {
    const facts = this.teller.current();
    return facts.started && facts.phase === "ready" && !(change.paused ?? this.view.paused) && !facts.buffering && !facts.seeking;
  }

  // ── Ce que dit le moteur ──

  private hear(event: CoreEvent): void {
    if (event.domain !== "playback" || event.type !== "session") return;
    if (event.session === this.id) return this.take(event.news);
    if (this.id === null) this.early.set(event.session, [...(this.early.get(event.session) ?? []), event.news]);
  }

  private take(news: PlayerSessionNews): void {
    switch (news.kind) {
      case "item":
        this.clock.set({ duration: news.item.runtimeSeconds ?? 0, position: this.clock.read().position || (news.item.resumeSeconds ?? 0) });
        return this.show({ item: news.item });
      case "itemRefused": return;
      case "state": return this.show({ state: news.state });
      case "order": return this.obey(news.order);
      case "overlay": return this.show({ overlay: news.view });
      case "presence": return this.show({ presence: news.presence });
      case "qualityNotice": return this.show({ notice: news });
      case "room": return this.ports.tellRoom(news.effect);
      case "leave": return this.ports.leave(news.to);
    }
  }

  private obey(order: PlayerOrder): void {
    switch (order.kind) {
      case "load": {
        const { load } = order;
        // Une pause faite pendant que le flux se préparait tient ; une ouverture neuve, elle, joue.
        const paused = load.startPaused || (this.view.load === null && this.view.paused);
        this.waiting = [];
        this.teller.open(load.load, paused);
        this.clock.set({
          position: load.startSeconds + load.offsetSeconds, buffered: 0, running: false,
          duration: load.durationSeconds ?? this.clock.read().duration,
        });
        return this.show({ load, paused, ready: false, buffering: true, ended: false });
      }
      case "play": return this.setPaused(false);
      case "pause": return this.setPaused(true);
      default:
        if (this.taken === this.load) this.relay(order);
        else this.waiting.push(order);
    }
  }

  private relay(order: PlayerOrder): void {
    const { surface } = this;
    if (!surface) return;
    if (order.kind === "seek") surface.seek(order.seconds);
    else if (order.kind === "audio") surface.audio(order.pick);
    else if (order.kind === "subtitle") surface.subtitle(order.subtitle);
    else if (order.kind === "tune") surface.tune(order.reserveSeconds, order.seekBackoffSeconds);
    else if (order.kind === "checkStream") surface.checkStream();
  }

  private ask(intent: Intent): void {
    if (this.door) void this.ports.ask(this.door, intent);
  }

  private show(change: Partial<SessionView>): void {
    this.view = { ...this.view, ...change };
    for (const listener of [...this.listeners]) listener();
  }
}
