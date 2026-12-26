import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ConnectivityView } from "@tentacle-tv/core/generated/ConnectivityView";

/** Le moteur est une porte qui note ce qu'on lui demande. */
const h = vi.hoisted(() => ({
  asked: [] as Array<Record<string, unknown>>,
  events: null as null | ((event: unknown) => void),
  started: null as unknown,
  sessionChanged: null as null | ((change: unknown) => void),
  suspect: null as null | (() => void),
}));

vi.mock("@tentacle-tv/api-client", () => {
  const door = { subscribe: (listener: (event: unknown) => void) => { h.events = listener; } };
  return {
    askCore: async (_door: unknown, intent: Record<string, unknown>) => {
      h.asked.push(intent);
      return intent.type === "start" ? { ok: true, data: h.started } : { ok: true, data: null };
    },
    onCoreDoorReady: (attach: (d: unknown) => void) => attach(door),
    whenCoreDoorSettled: async () => door,
    setNetworkSuspectListener: (listener: () => void) => { h.suspect = listener; },
    setOfflineHintSupplier: vi.fn(),
    setRequestTimeoutMs: vi.fn(),
  };
});
vi.mock("../session/appSession", () => ({
  getAppSession: () => ({ mode: "server" }),
  subscribeAppSession: vi.fn(),
  onSessionChange: (follower: (change: unknown) => void) => { h.sessionChanged = follower; },
}));

const ONLINE: ConnectivityView = {
  state: "online", manual: false, reachable: true, reason: null, case: null, copy: null, linkQuality: "fast",
  network: null, migration: null, migrationWords: null, retry: null,
};
const SERVER_DOWN: ConnectivityView = {
  ...ONLINE, state: "offline-auto", reachable: false, reason: "backend", case: "server",
  copy: { titleKey: "errors:connectivityServerTitle", hintKey: "errors:connectivityServerHint" },
};
const storage = (manual: boolean) => ({ getItem: () => (manual ? "1" : null) });
const settle = () => vi.advanceTimersByTimeAsync(0);
const said = () => h.asked.map(({ type }) => type);

async function open(manual = false) {
  const store = await import("./connectivityStore");
  store.openConnectivity(storage(manual));
  store.followEngineConnectivity();
  await settle();
  h.asked.length = 0;
  return store;
}

beforeEach(() => {
  vi.resetModules();
  vi.useFakeTimers();
  h.asked.length = 0;
  h.started = ONLINE;
});
afterEach(() => vi.useRealTimers());

describe("la connexion, telle que le moteur la dit", () => {
  it("laissée hors ligne, l'app s'ouvre hors ligne sans attendre le moteur", async () => {
    const store = await import("./connectivityStore");
    store.openConnectivity(storage(true));
    expect(store.isOfflineMode()).toBe(true);
    expect(store.getConnectivitySnapshot().state).toBe("offline-manual");
  });

  it("le moteur démarre au rythme du téléphone, jusqu'à Jellyfin, et sa vue fait foi", async () => {
    const store = await import("./connectivityStore");
    store.openConnectivity(storage(false));
    store.followEngineConnectivity();
    await settle();
    expect(h.asked).toEqual([{ domain: "connectivity", type: "start", onlineIntervalMs: 90_000, onlineFull: true }]);
    expect(store.getConnectivitySnapshot().state).toBe("online");
    h.events?.({ domain: "connectivity", type: "changed", view: SERVER_DOWN });
    expect(store.getConnectivitySnapshot()).toMatchObject({ state: "offline-auto", copy: SERVER_DOWN.copy });
  });

  it("le serveur répond mais son retour n'est pas confirmé : la cause reste dite", async () => {
    const store = await open();
    h.events?.({ domain: "connectivity", type: "changed", view: SERVER_DOWN });
    h.events?.({ domain: "connectivity", type: "changed", view: { ...SERVER_DOWN, reason: null, case: null, copy: null } });
    expect(store.getConnectivitySnapshot().copy).toEqual(SERVER_DOWN.copy);
    h.events?.({ domain: "connectivity", type: "changed", view: ONLINE });
    expect(store.getConnectivitySnapshot().copy).toBeNull();
  });

  it("passer hors ligne se voit tout de suite, et ne se dit qu'une fois", async () => {
    const store = await open();
    store.setManualOffline(true);
    expect(store.isOfflineMode()).toBe(true);
    store.setManualOffline(true);
    await settle();
    expect(h.asked).toEqual([{ domain: "connectivity", type: "setManual", on: true }]);
  });

  it("le réseau du téléphone vient avec la vue du moteur", async () => {
    const store = await open();
    expect(store.getConnectivitySnapshot().networkType).toBe("unknown");
    h.events?.({ domain: "connectivity", type: "changed", view: { ...ONLINE, network: "cellular" } });
    expect(store.getConnectivitySnapshot().networkType).toBe("cellular");
  });

  it("une requête du client qui échoue se signale ; un autre serveur se sonde", async () => {
    await open();
    h.suspect?.();
    h.sessionChanged?.({ identity: true, session: { mode: "direct" } });
    h.sessionChanged?.({ identity: false, session: { mode: "direct" } });
    h.sessionChanged?.({ identity: true, session: { mode: null } });
    await settle();
    expect(said()).toEqual(["suspect", "probe"]);
  });

  it("ce qui joue ne se dit qu'au changement", async () => {
    await open();
    const { setMusicPlaying, setKeptVideoPlaying } = await import("./probeQuiet");
    setMusicPlaying(false);
    setMusicPlaying(true);
    setMusicPlaying(true);
    setKeptVideoPlaying(true);
    await settle();
    expect(h.asked.map(({ playing }) => playing)).toEqual([{ keptVideo: false, music: true }, { keptVideo: true, music: true }]);
  });

  it("la fin d'une migration prévient ceux qui relisent", async () => {
    const store = await open();
    const ended = vi.fn();
    const off = store.onMigrationEnded(ended);
    h.events?.({ domain: "connectivity", type: "migrationEnded" });
    off();
    h.events?.({ domain: "connectivity", type: "migrationEnded" });
    expect(ended).toHaveBeenCalledTimes(1);
  });
});
