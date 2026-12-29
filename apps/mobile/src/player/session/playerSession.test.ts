import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CoreDoor, CoreEvent, Intent } from "@tentacle-tv/core";
import type { PlayerLoad } from "@tentacle-tv/core/generated/PlayerLoad";
import type { PlayerMotion } from "@tentacle-tv/core/generated/PlayerMotion";
import type { PlayerSessionNews } from "@tentacle-tv/core/generated/PlayerSessionNews";
import type { PlayerSetup } from "@tentacle-tv/core/generated/PlayerSetup";
import type { SurfaceHandle } from "../engine/surface";
import { PlayerSession } from "./playerSession";

const load = (number: number, change: Partial<PlayerLoad> = {}): PlayerLoad => ({
  load: number, engine: "system", kind: "file", url: "https://jf.test/film", reopening: false, startSeconds: 0, offsetSeconds: 0,
  startPaused: false, audio: null, subtitle: { kind: "off" }, files: [], durationSeconds: 6000, title: "Mire", subtitleLine: null,
  posterUrl: null, bitrate: null, reserveSeconds: null, seekBackoffSeconds: 0, ...change,
});

const STILL: PlayerMotion = { started: false, paused: false, buffering: true, ended: false, running: false, positionSeconds: 0, bufferedSeconds: 0 };

/** Un moteur de doublure : il note ce qu'on lui demande, et dit ce qu'on lui fait dire. */
function engine() {
  let heard: (event: CoreEvent) => void = () => undefined;
  let next = 0;
  const asked: Intent[] = [];
  const door = { subscribe: (listener: typeof heard) => { heard = listener; return () => undefined; } } as unknown as CoreDoor;
  const say = (session: number, news: PlayerSessionNews) => heard({ domain: "playback", type: "session", session, news } as CoreEvent);
  /** Où en est un lecteur tenu en natif. */
  const moves = (session: number, change: Partial<PlayerMotion>) => heard({ domain: "playback", type: "motion", session, motion: { ...STILL, ...change } } as CoreEvent);
  /** Ce que le moteur dit AVANT que son numéro ne soit rendu. */
  let before: (session: number) => void = () => undefined;
  const ask = vi.fn(async (_door: CoreDoor, intent: Intent) => {
    asked.push(intent);
    if (intent.type !== "openSession") return { ok: true, data: null };
    next += 1;
    before(next);
    return { ok: true, data: { session: next } };
  });
  return { door, ask, asked, say, moves, saysFirst: (what: typeof before) => { before = what; }, types: () => asked.map((intent) => intent.type) };
}

const surface = () => ({
  seek: vi.fn(), audio: vi.fn(), subtitle: vi.fn(), checkStream: vi.fn(), release: vi.fn(), enterPictureInPicture: vi.fn(),
}) satisfies SurfaceHandle;

describe("la séance vue de l'app", () => {
  let core: ReturnType<typeof engine>;
  let session: PlayerSession;
  const leave = vi.fn();
  const target = (itemId: string) => ({ itemId, version: null, startSeconds: null, fromServer: false });
  const setup = {} as PlayerSetup;
  const order = (number: number, change?: Partial<PlayerLoad>): PlayerSessionNews => ({ kind: "order", order: { kind: "load", load: load(number, change) } });

  beforeEach(() => {
    leave.mockClear();
    core = engine();
    session = new PlayerSession({ door: async () => core.door, ask: core.ask as never, leave });
  });

  it("prend ce que le moteur a dit avant de donner son numéro", async () => {
    core.saysFirst((id) => core.say(id, order(1)));
    await session.open(target("film"), setup);
    expect(session.read().load?.load).toBe(1);
  });

  it("d'un épisode à l'autre, ferme PUIS ouvre", async () => {
    await session.open(target("e1"), setup);
    await session.open(target("e2"), setup);
    expect(core.types()).toEqual(["openSession", "closeSession", "openSession"]);
    // Une salle « Regarder ensemble » ne le voit pas partir ; quitter le lecteur, si.
    const closes = () => core.asked.flatMap((intent) => (intent.type === "closeSession" ? [intent.next] : []));
    expect(closes()).toEqual([true]);
    await session.close();
    expect(closes()).toEqual([true, false]);
  });

  it("dans une salle, la lecture se demande et part sur l'ordre du moteur ; une pause se fait tout de suite", async () => {
    await session.open(target("film"), setup);
    core.say(1, order(1));
    core.say(1, { kind: "state", state: { inRoom: true } as never });
    session.askPaused(true);
    expect(session.read().paused).toBe(true);
    session.askPaused(false);
    expect(session.read().paused).toBe(true);
    expect(core.asked.at(-1)).toMatchObject({ type: "sessionGesture", gesture: { kind: "play" } });
    core.say(1, { kind: "order", order: { kind: "play" } });
    expect(session.read().paused).toBe(false);
  });

  it("hors d'une salle, la lecture n'attend personne ; le rattrapage doux d'une salle change la vitesse", async () => {
    await session.open(target("film"), setup);
    core.say(1, order(1));
    session.askPaused(true);
    session.askPaused(false);
    expect(session.read().paused).toBe(false);
    core.say(1, { kind: "order", order: { kind: "rate", rate: 1.03 } });
    expect(session.read().rate).toBe(1.03);
  });

  describe("un lecteur tenu en natif", () => {
    const held = { native: ["mpv", "cast"] } as unknown as PlayerSetup;

    it("se monte avec le numéro de sa séance ; ses gestes vont au moteur, l'écran suit ce qu'il en dit", async () => {
      await session.open(target("film"), held);
      core.say(1, order(1, { engine: "mpv" }));
      expect(session.read()).toMatchObject({ native: 1, paused: false, opening: true });
      session.askPaused(true);
      expect(core.asked.at(-1)).toMatchObject({ type: "sessionGesture", gesture: { kind: "pause" } });
      expect(session.read().paused).toBe(false);
      core.moves(1, { started: true, paused: true, buffering: false, positionSeconds: 42, bufferedSeconds: 60 });
      expect(session.read()).toMatchObject({ paused: true, started: true, ready: true, opening: false, buffering: false });
      expect(session.clock.read()).toMatchObject({ position: 42, buffered: 60, running: false });
      session.askPaused(false);
      expect(core.asked.at(-1)).toMatchObject({ gesture: { kind: "play" } });
      expect(core.types()).not.toContain("sessionReport");
    });

    it("prend ce qui s'est dit avant son numéro, dans l'ordre", async () => {
      core.saysFirst((id) => { core.say(id, order(1, { engine: "mpv" })); core.moves(id, { started: true, positionSeconds: 7 }); });
      await session.open(target("film"), held);
      expect(session.read()).toMatchObject({ native: 1, started: true });
      expect(session.clock.read().position).toBe(7);
    });

    it("le lecteur du système prend la suite : il redevient l'affaire de l'app", async () => {
      await session.open(target("film"), held);
      core.say(1, order(1, { engine: "mpv" }));
      core.moves(1, { started: true });
      core.say(1, order(2, { engine: "system" }));
      expect(session.read()).toMatchObject({ native: null, started: true, ready: false });
      core.moves(1, { positionSeconds: 999 });
      expect(session.clock.read().position).toBe(0);
    });

    it("« Pause » avant le premier flux : le film s'ouvrira en pause", async () => {
      const opening = session.open(target("film"), held);
      session.askPaused(true);
      await opening;
      expect(core.asked.at(-1)).toMatchObject({ gesture: { kind: "pause" } });
      expect(session.read().paused).toBe(true);
    });
  });

  it("une ouverture dépassée est refermée sans rien montrer", async () => {
    await session.open(target("e0"), setup);
    const passed = session.open(target("e1"), setup);
    const wanted = session.open(target("e2"), setup);
    await Promise.all([passed, wanted]);
    core.say(2, order(1, { title: "trop tard" }));
    core.say(3, order(1));
    expect(session.read().load?.title).toBe("Mire");
    const closed = core.asked.flatMap((intent) => (intent.type === "closeSession" ? [intent.session] : []));
    expect(closed).toEqual([1, 2]);
  });

  it("un ordre attend que le lecteur ait pris l'ouverture qui le précède", async () => {
    await session.open(target("film"), setup);
    const player = surface();
    session.attach(player);
    core.say(1, order(1));
    core.say(1, { kind: "order", order: { kind: "seek", seconds: 42 } });
    expect(player.seek).not.toHaveBeenCalled();
    session.tookLoad(1);
    expect(player.seek).toHaveBeenCalledWith(42);
    core.say(1, { kind: "order", order: { kind: "checkStream" } });
    expect(player.checkStream).toHaveBeenCalled();
  });

  it("une pause faite pendant la préparation tient ; un flux rouvert suit ce que dit le moteur", async () => {
    await session.open(target("film"), setup);
    session.setPaused(true);
    core.say(1, order(1));
    expect(session.read().paused).toBe(true);
    core.say(1, order(2, { reopening: true, startPaused: false }));
    expect(session.read().paused).toBe(false);
  });

  it("l'attente se montre jusqu'à la première image, et ne revient ni quand le flux se refait, ni quand on s'en va", async () => {
    await session.open(target("film"), setup);
    core.say(1, order(1));
    expect(session.read()).toMatchObject({ opening: true, started: false });
    session.teller.tell(1, { phase: "ready", started: true, buffering: false });
    core.say(1, order(2, { reopening: true }));
    expect(session.read()).toMatchObject({ opening: false, started: true });
    await session.close();
    expect(session.read()).toMatchObject({ opening: false, item: null });
  });

  it("dit le temps du film, pas celui du flux converti", async () => {
    await session.open(target("film"), setup);
    core.say(1, order(1, { startSeconds: 0, offsetSeconds: 600 }));
    session.progressed(12, 30);
    expect(session.clock.read()).toMatchObject({ position: 612, buffered: 630, duration: 6000 });
  });

  it("relit tout au retour devant, et reprend une ouverture manquée", async () => {
    await session.open(target("film"), setup);
    core.say(1, order(1));
    core.ask.mockResolvedValueOnce({ ok: true, data: { item: null, state: {}, load: load(3), overlay: null, presence: { kind: "paused" } } } as never);
    await session.reread();
    expect(session.read()).toMatchObject({ load: { load: 3 }, presence: { kind: "paused" } });
  });

  it("sans moteur, le dit au lieu d'attendre", async () => {
    session = new PlayerSession({ door: async () => null, ask: core.ask as never, leave });
    await session.open(target("film"), setup);
    expect(session.read()).toMatchObject({ dead: true, opening: false });
  });

  it("dit où aller, et plus rien une fois fermée", async () => {
    await session.open(target("film"), setup);
    core.say(1, { kind: "leave", to: { kind: "next" } });
    expect(leave).toHaveBeenCalledWith({ kind: "next" });
    void session.close();
    core.say(1, { kind: "leave", to: { kind: "end" } });
    expect(leave).toHaveBeenCalledOnce();
    expect(session.read().load).toBeNull();
  });

  it("quittée, elle se ferme tout de suite et laisse l'écran tel quel : ni image éteinte, ni commandes redessinées", async () => {
    await session.open(target("film"), setup);
    core.say(1, order(1));
    session.teller.tell(1, { phase: "ready", started: true, buffering: false });
    const before = session.read();
    void session.fold();
    expect(core.types().at(-1)).toBe("closeSession");
    expect(session.read()).toEqual({ ...before, closing: true });
    // Le film mis en pause, mpv le raconte ; un dernier état du moteur arrive : rien ne bouge plus.
    session.heardPaused(true);
    session.teller.tell(1, { paused: true }, { kind: "pauseChanged" });
    core.say(1, { kind: "leave", to: { kind: "end" } });
    void session.fold();
    expect(session.read()).toEqual({ ...before, closing: true });
    expect(leave).not.toHaveBeenCalled();
    expect(core.types().filter((type) => type === "closeSession")).toHaveLength(1);
    void session.end();
    expect(session.read().load).toBeNull();
  });
});
