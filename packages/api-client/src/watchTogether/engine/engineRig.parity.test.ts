/**
 * Banc de parité du moteur de synchronisation — le MONTAGE d'un client : le
 * VRAI crochet `useGroupSyncEngine` (React monté sans DOM), sa vraie horloge
 * (`clockSync`), un lecteur simulé, et la consignation de tout ce qui entre
 * dans le moteur et de tout ce qui en sort.
 *
 * Chaque client a SON graphe de modules (`vi.resetModules`) : sa fenêtre
 * d'horloge, son appareil de jetons de seek, son canal — et son horloge
 * murale, décalée de celle du serveur (`Date.now` rend l'heure du monde plus
 * le décalage du client en train d'agir).
 *
 * Forme de la trace (une entrée par ligne, JSON) :
 *   ["i", heure locale, horloge monotone, sorte, charge?]   une ENTRÉE du moteur
 *   ["r", méthode, valeur, argument?]                       une lecture du lecteur
 *   ["c", méthode, argument?]                               une commande au lecteur
 *   ["o", sorte, charge?]                                   une SORTIE du moteur
 */
import { describe, expect, it, vi } from "vitest";
import { isStaleRoomState, type WsClientMessage, type WsServerMessage, type WtRoomStateDto } from "@tentacle-tv/shared";
import { SimPlayer, type SimPlayerSpec, type TraceEntry } from "./simPlayer.parity.test";

type EngineApi = ReturnType<typeof import("./useGroupSyncEngine").useGroupSyncEngine>;
type Listener<T> = (value: T) => void;

/** Le client en train d'agir : son décalage d'horloge s'applique à `Date.now`. */
let current: ClientRig | null = null;

/** Exécute `fn` au nom de `rig` : son horloge murale, ses minuteries. */
function acting(rig: ClientRig | null, fn: () => void): void {
  const before = current;
  current = rig;
  try { fn(); } finally { current = before; }
}

/** L'heure du MONDE (celle du serveur), quel que soit le client en train d'agir. */
export let worldNow: () => number = () => Date.now();

/** Pose le monde simulé : minuteries et horloges factices, `Date.now` par client. */
export function installWorld(startMs: number): void {
  vi.useFakeTimers({ now: startMs, toFake: ["setTimeout", "clearTimeout", "setInterval", "clearInterval", "Date", "performance"] });
  const fakeNow = Date.now.bind(Date);
  worldNow = fakeNow;
  Date.now = () => fakeNow() + (current?.spec.clockOffsetMs ?? 0);
  // Une minuterie tourne au nom de qui l'a posée ; celles du MOTEUR (posées
  // depuis ses fichiers) sont consignées comme des entrées à leur échéance.
  const wrap = (fn: (...args: unknown[]) => void) => {
    const owner = current;
    const caller = new Error().stack?.split("\n")[3] ?? "";
    const engine = owner !== null && /\/watchTogether\/engine\/use[A-Z]/.test(caller);
    return (...args: unknown[]) => {
      const before = current;
      current = owner;
      try {
        if (engine) owner!.input("timer");
        fn(...args);
      } finally {
        current = before;
      }
    };
  };
  const { setTimeout: fakeTimeout, setInterval: fakeInterval } = globalThis;
  globalThis.setTimeout = ((fn: (...args: unknown[]) => void, ms?: number) => fakeTimeout(wrap(fn), ms)) as typeof setTimeout;
  globalThis.setInterval = ((fn: (...args: unknown[]) => void, ms?: number) => fakeInterval(wrap(fn), ms)) as typeof setInterval;
}

export function uninstallWorld(): void {
  current = null;
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.doUnmock("../../socket/tentacleSocket");
  vi.doUnmock("../context");
}

export interface ClientSpec {
  userId: string;
  /** Horloge murale de l'appareil − horloge du serveur (ms). */
  clockOffsetMs: number;
  /** Graine du tirage de l'appareil (jetons de seek). */
  seed: number;
  player: SimPlayerSpec;
  /** Le titre que CE lecteur ouvre (défaut : celui de la salle) et où il s'ouvre (défaut : là où est la salle). */
  itemId?: string;
  startSeconds?: number;
}

/** Ce que le client envoie au serveur (le banc l'achemine). */
export type Uplink = (rig: ClientRig, message: WsClientMessage | { type: "ping"; t: number }) => void;

const g = globalThis as Record<string, unknown>;

export class ClientRig {
  readonly trace: string[] = [];
  readonly player: SimPlayer;
  device = "";
  socketOpen = true;
  room: WtRoomStateDto | null = null;
  private api!: EngineApi;
  private act!: (fn: () => void) => void;
  private render!: () => void;
  private unmountRoot!: () => void;
  private clock!: typeof import("../../socket/clockSync");
  private readonly messageListeners = new Set<Listener<WsServerMessage>>();
  private readonly statusListeners = new Set<Listener<string>>();
  private pingTimer: ReturnType<typeof setInterval> | null = null;
  private cadenceMs: number | null = null;
  private claim: number | undefined;

  readonly itemId: string;

  constructor(readonly spec: ClientSpec, roomItemId: string, private readonly uplink: Uplink) {
    this.itemId = spec.itemId ?? roomItemId;
    const log = (entry: TraceEntry) => { this.trace.push(JSON.stringify(entry)); };
    this.player = new SimPlayer(spec.player, log, {
      buffering: (buffering, freezeAt) => this.as(() => { this.input("buffering", [buffering, freezeAt ?? null]); this.api.notifyBuffering(buffering, freezeAt); }),
      playState: (paused) => this.as(() => { this.input("playState", paused); this.api.notifyPlayState(paused); }),
      seeked: (seconds, explicit) => this.as(() => { this.input("seeked", [seconds, explicit]); this.api.notifySeek(seconds, explicit ? { explicit: true } : undefined); }),
    });
  }

  /** Agit au nom de ce client (son horloge murale). */
  private as(fn: () => void): void {
    acting(this, fn);
  }

  input(kind: string, payload?: unknown): void {
    this.as(() => {
      const entry: TraceEntry = ["i", Date.now(), performance.now(), kind];
      if (payload !== undefined) entry.push(payload);
      this.trace.push(JSON.stringify(entry));
    });
  }

  private out(kind: string, payload?: unknown): void {
    this.trace.push(JSON.stringify(payload === undefined ? ["o", kind] : ["o", kind, payload]));
  }

  private ping(): void {
    if (this.socketOpen) this.as(() => this.uplink(this, { type: "ping", t: Date.now() }));
  }

  private armClockTimer(): void {
    if (this.pingTimer) { clearInterval(this.pingTimer); this.pingTimer = null; }
    if (this.cadenceMs !== null && this.socketOpen) this.pingTimer = setInterval(() => this.ping(), this.cadenceMs);
  }

  /** Monte le moteur de ce client sur son lecteur, dans la salle `room`. */
  async mount(room: WtRoomStateDto, startSeconds: number): Promise<void> {
    vi.resetModules();
    vi.spyOn(Math, "random").mockReturnValue((this.spec.seed % 9973) / 9973);
    vi.doMock("../../socket/tentacleSocket", () => ({
      sampleClock: () => { this.out("sampleClock"); this.ping(); return this.socketOpen; },
      setClockSampling: (ms: number | null) => { this.out("clockSampling", ms); this.cadenceMs = ms; this.armClockTimer(); },
      getSocketStatus: () => (this.socketOpen ? "open" : "closed"),
      onSocketStatus: (listener: Listener<string>) => {
        this.statusListeners.add(listener);
        listener(this.socketOpen ? "open" : "closed");
        return () => this.statusListeners.delete(listener);
      },
      subscribeSocket: (listener: Listener<WsServerMessage>) => {
        this.messageListeners.add(listener);
        return () => this.messageListeners.delete(listener);
      },
    }));
    const send = (message: WsClientMessage): boolean => {
      if (!this.socketOpen) return false;
      this.out("send", message);
      this.uplink(this, message);
      return true;
    };
    const serverNow = () => Date.now() + (this.clock.getClockOffsetMs() ?? 0);
    vi.doMock("../context", () => ({
      useWatchTogetherOrIdle: () => ({ room: this.room, send, serverNow, isInGroup: true, selfId: this.spec.userId }),
    }));
    const React = await import("react");
    const { createRoot } = await import("react-dom/client");
    const { useGroupSyncEngine } = await import("./useGroupSyncEngine");
    this.clock = await import("../../socket/clockSync");
    this.device = (await import("./groupSyncRefs")).WT_SEEK_DEVICE;

    g.IS_REACT_ACT_ENVIRONMENT = true;
    g.window ??= globalThis;
    const doc: Record<string, unknown> = { nodeType: 9, activeElement: null, addEventListener() {}, removeEventListener() {} };
    doc.defaultView = { document: doc, HTMLIFrameElement: class {} };
    const container = { nodeType: 1, tagName: "DIV", nodeName: "DIV", namespaceURI: "http://www.w3.org/1999/xhtml", ownerDocument: doc, addEventListener() {}, removeEventListener() {} };
    const transportRef = { current: this.player.port };
    const Rig = () => {
      this.api = useGroupSyncEngine({ itemId: this.itemId, transportRef, claimStartSeconds: this.claim });
      return null;
    };
    const root = createRoot(container as never);
    this.act = (fn) => { void React.act(fn); };
    // Un élément neuf à chaque fois : React rejoue le crochet avec la séance du moment.
    this.render = () => root.render(React.createElement(Rig));
    this.unmountRoot = () => root.unmount();

    // Le canal s'ouvre : un premier échantillon d'horloge, comme le vrai socket.
    this.ping();
    this.room = room;
    this.as(() => {
      this.player.load(startSeconds);
      this.input("mount", {
        room, itemId: this.itemId, selfId: this.spec.userId, device: this.device,
        precision: this.spec.player.precision, bare: this.spec.player.bare === true, claimStartSeconds: null,
      });
      this.act(() => this.render());
    });
  }

  /** Un message du serveur arrive sur le canal de ce client. */
  deliver(message: WsServerMessage): void {
    if (!this.socketOpen) return;
    this.as(() => this.act(() => {
      if (message.type === "pong") {
        this.input("pong", [message.t, message.serverTime]);
        if (typeof message.t === "number" && typeof message.serverTime === "number") this.clock.recordClockSample(message.t, message.serverTime);
      } else {
        this.input("msg", message);
      }
      for (const listener of [...this.messageListeners]) listener(message);
      if (message.type === "wt:state" && !isStaleRoomState(this.room, message.state)) {
        this.room = message.state;
        this.render();
      }
    }));
  }

  /** Le canal se ferme ou se rouvre. */
  setSocket(open: boolean): void {
    this.as(() => {
      this.input("status", open);
      this.socketOpen = open;
      this.armClockTimer();
      for (const listener of [...this.statusListeners]) listener(open ? "open" : "closed");
      if (open) this.ping();
    });
  }

  /** L'utilisateur appuie sur lecture : la salle la prend, sinon le lecteur joue. */
  userPlay(): void {
    this.as(() => {
      this.input("requestPlay");
      const taken = this.api.requestPlay();
      this.out("ret", taken);
      if (!taken) this.player.userPlay();
    });
  }

  /** La position de reprise du lanceur est connue : le titre peut être lancé pour le groupe. */
  setClaim(seconds: number): void {
    this.as(() => { this.claim = seconds; this.input("claim", seconds); this.act(() => this.render()); });
  }

  /** Le titre est illisible ici ; l'utilisateur masque « à suivre » ; il refuse un saut. */
  fatal(): void { this.as(() => { this.input("fatal"); this.api.notifyFatalError(); }); }
  dismissAutoNext(): void { this.as(() => { this.input("autoNextDismiss"); this.api.notifyAutoNextDismiss(); }); }
  dismissSkip(): void { this.as(() => { this.input("skipDismiss", "Outro"); this.api.notifySkipIntroDismiss("Outro"); }); }

  userPause(): void { this.as(() => this.player.userPause()); }
  selfStart(): void { this.as(() => this.player.selfStart()); }
  userSeek(seconds: number): void { this.as(() => this.player.userSeek(seconds)); }
  stall(ms: number, moving = false): void { this.as(() => this.player.stall(ms, moving)); }

  unmount(): void {
    this.as(() => { this.input("unmount"); this.act(() => this.unmountRoot()); });
  }
}

describe("banc de parité — montage d'un client", () => {
  it("monte le vrai moteur : il se déclare au groupe et lit l'heure de SON appareil", async () => {
    installWorld(1_794_000_000_000);
    const sent: unknown[] = [];
    const rig = new ClientRig(
      { userId: "u1", clockOffsetMs: 1_250, seed: 7, player: { precision: "fine", loadMs: 300, playLatencyMs: 40, seekLatencyMs: 100, rateSkew: 0, autoplay: false } },
      "item-a",
      (_, message) => sent.push(message),
    );
    await rig.mount({
      groupId: "g1", hostUserId: "u1", epoch: 1, itemId: "item-a", paused: true, positionTicks: 0, stateAtServerTime: 0,
      pauseReason: "buffering", waitingForUserIds: [], members: [],
    }, 0);
    const mount = JSON.parse(rig.trace.find((line) => line.startsWith('["i"') && line.includes('"mount"'))!) as unknown[];
    expect(mount[1]).toBe(1_794_000_001_250);
    expect(sent).toEqual([
      { type: "ping", t: 1_794_000_001_250 },
      { type: "wt:presence", inPlayback: true, itemId: "item-a", protocolVersion: 2, rttMs: undefined },
      { type: "wt:buffering", buffering: true, rttMs: undefined },
    ]);
    rig.unmount();
    uninstallWorld();
  });
});
