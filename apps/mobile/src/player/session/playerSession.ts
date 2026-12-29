/**
 * LA SÉANCE DE LECTURE vue de l'app. Le moteur en décide tout (`core/…/playback/session`) ; ici : l'ouvrir, tenir ce qu'il
 * dit à l'écran, remettre ses ordres au lecteur en place, lui raconter ce que fait celui-ci. Aucune règle.
 *
 * Un lecteur tenu en NATIF (`PlayerSetup.native`) se passe de l'app : le moteur le mène, et dit à l'écran où il en est
 * (`motion`). Seul le lecteur du système se mène d'ici.
 *
 * Une séance vit plus longtemps que l'écran qui la montre : d'un épisode à l'autre, le même objet ferme un titre et ouvre
 * le suivant — dans cet ordre, pour que « Vous regardez encore ? » garde son compte.
 */
import type { CoreDoor, CoreEvent, Intent } from "@tentacle-tv/core";
import type { PlayerEngine } from "@tentacle-tv/core/generated/PlayerEngine";
import type { PlayerGesture } from "@tentacle-tv/core/generated/PlayerGesture";
import type { PlayerLoad } from "@tentacle-tv/core/generated/PlayerLoad";
import type { PlayerMotion } from "@tentacle-tv/core/generated/PlayerMotion";
import type { PlayerOrder } from "@tentacle-tv/core/generated/PlayerOrder";
import type { PlayerSessionNews } from "@tentacle-tv/core/generated/PlayerSessionNews";
import type { PlayerSessionReading } from "@tentacle-tv/core/generated/PlayerSessionReading";
import type { PlayerSetup } from "@tentacle-tv/core/generated/PlayerSetup";
import type { PlayerTarget } from "@tentacle-tv/core/generated/PlayerTarget";
import type { SoundFact } from "@tentacle-tv/core/generated/sound/SoundFact";
import type { SurfaceHandle } from "../engine/surface";
import { FilmClock } from "./clock";
import { Teller } from "./teller";
import { relayTo, type SessionPorts } from "./sessionPorts";
import { afterEdges, CLOSED, type PlayerEdges, type SessionView } from "./sessionView";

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
  private early: CoreEvent[] = [];
  /** Les lecteurs que l'app tient en natif. */
  private natives: readonly PlayerEngine[] = [];
  private surface: SurfaceHandle | null = null;
  /** Les ordres d'une ouverture que le lecteur n'a pas encore prise. */
  private waiting: PlayerOrder[] = [];
  private taken = 0;

  constructor(private readonly ports: SessionPorts) {
    this.teller.onEdge = (facts) => {
      this.clock.set({ running: this.moves({}) });
      this.follow({ started: facts.started, paused: this.view.paused, buffering: facts.buffering, ended: facts.phase === "ended" });
    };
  }

  read = (): SessionView => this.view;

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => { this.listeners.delete(listener); };
  };

  /** Ouvre un titre à la place de celui d'avant. */
  async open(target: PlayerTarget, setup: PlayerSetup): Promise<void> {
    // Un titre après l'autre dans le même lecteur : une salle « Regarder ensemble » ne le voit pas partir.
    this.close({ next: true });
    const asked = ++this.asked;
    this.natives = setup.native ?? [];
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
      if (session !== null) void this.ports.ask(door, { domain: "playback", type: "closeSession", session, next: false });
      return;
    }
    if (session === null) return this.show({ opening: false, dead: true });
    this.id = session;
    // « Pause » avant même le numéro : le film s'ouvrira en pause.
    if (this.view.paused) this.gesture({ kind: "pause" });
    const early = this.early;
    this.early = [];
    for (const event of early) this.hear(event);
  }

  /** Ferme le titre ; tout ce qui restait à dire part. Rend la main quand Jellyfin a tout reçu. */
  close({ next = false } = {}): Promise<unknown> {
    const told = this.hangUp(next);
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

  private hangUp(next = false): Promise<unknown> {
    this.asked += 1;
    const { door, id } = this;
    this.teller.close();
    this.id = null;
    this.early = [];
    this.waiting = [];
    if (!door || id === null) return Promise.resolve();
    return this.ports.ask(door, { domain: "playback", type: "closeSession", session: id, next });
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

  /**
   * « Lecture », « Pause », demandées par quelqu'un. Dans une salle « Regarder ensemble », la lecture se DEMANDE : elle repart pour
   * tous au même instant, sur l'ordre du moteur. Une pause se fait tout de suite, et la salle l'apprend de ce qu'on raconte.
   * Un lecteur tenu en natif : le moteur le lui dit, et l'écran le suit.
   */
  askPaused(paused: boolean): void {
    const { native, load, state } = this.view;
    if (native !== null) return this.gesture({ kind: paused ? "pause" : "play" });
    if (!paused && this.view.paused && state?.inRoom) return this.gesture({ kind: "play" });
    // Rien n'est encore ouvert : le moteur choisira le lecteur, et l'ouvrira en pause.
    if (load === null) this.gesture({ kind: paused ? "pause" : "play" });
    this.setPaused(paused);
  }

  /** Lecture et pause : le lecteur les fait, puis les raconte. */
  setPaused(paused: boolean): void {
    if (this.view.paused === paused || this.view.closing) return;
    this.show({ paused });
    this.clock.set({ running: this.moves({ paused }) });
    this.teller.tell(this.load, { paused }, { kind: "pauseChanged" });
  }

  /** Au temps du film. */
  seekTo(seconds: number): void {
    this.gesture({ kind: "seek", request: { to: seconds } });
  }

  seekBy(delta: number): void {
    this.gesture({ kind: "seek", request: { by: delta } });
  }

  /** Android gèle le JavaScript derrière l'app : au retour, tout ce qui vaut encore se relit. */
  async reread(): Promise<void> {
    const { door, id } = this;
    if (!door || id === null) return;
    const reply = await this.ports.ask(door, { domain: "playback", type: "readSession", session: id });
    if (!reply.ok || id !== this.id) return;
    const { item, state, load, overlay, presence, motion } = reply.data as PlayerSessionReading;
    this.show({ item, state, overlay, presence });
    if (load && load.load !== this.view.load?.load) this.obey({ kind: "load", load });
    if (motion) this.moved(motion);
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
    for (const order of orders) relayTo(this.surface, order);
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

  /** Ce que le système a fait au son du lecteur que l'app mène ; la reprise, s'il y en a une, est un ordre du moteur. */
  heardSound = (fact: SoundFact): void => {
    if (this.id !== null) this.ask({ domain: "playback", type: "playerNews", session: this.id, news: { kind: "sound", fact } });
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
    if (event.domain !== "playback" || (event.type !== "session" && event.type !== "motion")) return;
    if (this.id === null) this.early.push(event);
    else if (event.session !== this.id) return;
    else if (event.type === "motion") this.moved(event.motion);
    else this.take(event.news);
  }

  /** Où en est un lecteur tenu en natif. */
  private moved(motion: PlayerMotion): void {
    if (this.view.closing || this.view.native === null) return;
    this.clock.set({ position: motion.positionSeconds, buffered: motion.bufferedSeconds, running: motion.running });
    this.follow(motion);
  }

  private follow(edges: PlayerEdges): void {
    const change = afterEdges(this.view, edges);
    if (change) this.show(change);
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
      // L'avis à montrer est dans l'état (`screen.advice`).
      case "qualityNotice": return;
      case "leave": return this.ports.leave(news.to);
    }
  }

  private obey(order: PlayerOrder): void {
    switch (order.kind) {
      case "load": return this.loads(order.load);
      case "play": return this.setPaused(false);
      case "pause": return this.setPaused(true);
      // Le rattrapage doux d'une salle : le lecteur en place la prend au rendu.
      case "rate": return this.view.rate === order.rate ? undefined : this.show({ rate: order.rate });
      default:
        if (this.taken === this.load) relayTo(this.surface, order);
        else this.waiting.push(order);
    }
  }

  private loads(load: PlayerLoad): void {
    // Une pause faite pendant que le flux se préparait tient ; une ouverture neuve, elle, joue.
    const paused = load.startPaused || (this.view.load === null && this.view.paused);
    const native = this.natives.includes(load.engine) ? this.id : null;
    this.waiting = [];
    if (native === null) this.teller.open(load.load, paused);
    else this.teller.close();
    this.clock.set({
      position: load.startSeconds + load.offsetSeconds, buffered: 0, running: false,
      duration: load.durationSeconds ?? this.clock.read().duration,
    });
    this.show({ load, native, paused, ready: false, buffering: true, ended: false });
  }

  private ask(intent: Intent): void {
    if (this.door) void this.ports.ask(this.door, intent);
  }

  private show(change: Partial<SessionView>): void {
    this.view = { ...this.view, ...change };
    for (const listener of [...this.listeners]) listener();
  }
}
