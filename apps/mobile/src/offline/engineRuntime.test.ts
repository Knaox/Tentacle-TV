import { beforeEach, describe, expect, it, vi } from "vitest";

type Listener = (event: { domain: string; type: string } & Record<string, unknown>) => void;

const env = vi.hoisted(() => ({
  asked: [] as Array<{ type: string } & Record<string, unknown>>,
  mode: "server" as string | null,
  opens: true,
  listener: null as Listener | null,
  onSession: null as ((change: { identity: boolean }) => void) | null,
}));

vi.mock("@tentacle-tv/shared", () => ({ i18n: { language: "fr", getResource: (_language: string, _space: string, key: string) => key, on: () => undefined } }));
vi.mock("@tentacle-tv/api-client", () => {
  class CoreRefusal extends Error {
    constructor(readonly code: string) { super(code); }
  }
  const door = { subscribe: (listener: Listener) => { env.listener = listener; } };
  return {
    CoreRefusal, NO_CORE: "no_core",
    onCoreDoorReady: (attach: (d: typeof door) => void) => attach(door),
    whenCoreDoorSettled: async () => door,
    askCore: async (_door: unknown, intent: { type: string }) => {
      env.asked.push(intent as never);
      if (intent.type === "engineOpen" && !env.opens) return { ok: false, code: "offline_storage" };
      const data: Record<string, unknown> = {
        engineOpen: { opening: { found: 12, saved: false, climbDeferred: false, rebuilt: false } },
        engineStatus: { account: "compte", pending: 0 }, list: [{ id: 1, itemId: "film" }], diskUsage: 7,
        surface: { visible: true, canKeep: true, canLight: true, keepRight: "granted", ready: 1, active: 0 }, onDevice: { items: [{ itemId: "film", state: "complete" }], groups: [] },
        transferSettings: { wifiOnly: false, background: true, cellularAccepted: false, waits: null },
      };
      return { ok: true, data: data[intent.type] ?? null };
    },
  };
});
vi.mock("../auth/storedUser", () => ({ confirmStoredUser: () => undefined }));
vi.mock("../session/appSession", () => ({ getAppSession: () => ({ mode: env.mode }), onSessionChange: (f: never) => { env.onSession = f; } }));
vi.mock("../../modules/offline-storage", () => ({
  setExcludedFromBackup: () => true,
  startOfflineHost: () => { env.asked.push({ type: "startOfflineHost" }); return true; },
}));
vi.mock("../../modules/offline-storage/publicLog", () => ({ publicLog: () => undefined }));
vi.mock("./engine/deviceFiles", () => ({ prepareOfflineRoot: () => "file:///doc/offline" }));
vi.mock("../core/appInFront", () => ({ isAppInFront: () => true }));
vi.mock("./deviceSettings", () => ({ isLiveTransfers: () => true, isNotifyReady: () => true, subscribeDeviceSettings: () => () => undefined }));
vi.mock("./notices", () => ({ postOfflineNotice: () => undefined }));
vi.mock("./screenAwake", () => ({ onEngineBusy: () => undefined, releaseScreen: () => undefined }));

const types = (): string[] => env.asked.map((intent) => intent.type);
const flush = () => new Promise((resolve) => setTimeout(resolve, 0));

async function fresh() {
  vi.resetModules();
  Object.assign(env, { asked: [], listener: null, onSession: null });
  return { runtime: await import("./engineRuntime"), mirror: await import("./engine/mirror") };
}

beforeEach(() => Object.assign(env, { mode: "server", opens: true }));

describe("l'ouverture de la base des titres gardés", () => {
  it("s'ouvre une fois, au même endroit que les versions d'avant, puis lit ses réglages et sa liste", async () => {
    const { runtime, mirror } = await fresh();
    runtime.followEngineOffline();
    await Promise.all([runtime.whenOfflineReady(), runtime.whenOfflineReady()]);
    const opening = env.asked.filter((intent) => intent.type === "engineOpen");
    expect(opening).toMatchObject([{ dbPath: "file:///doc/offline/tentacle-offline.db", mediaRoot: "file:///doc/offline" }]);
    expect(mirror.entriesOf("compte")).toHaveLength(1);
    expect(mirror.transferSettings()?.wifiOnly).toBe(false);
    // Le natif écoute d'abord, puis le moteur a les mots : la première demande a un pilote, et sa notification un texte.
    expect(types().slice(0, 3)).toEqual(["startOfflineHost", "followTransfers", "engineOpen"]);
    expect(env.asked[1]).toMatchObject({ setup: { lang: "fr", live: true, notifyReady: true, words: { titles: { one: "liveCount_one", other: "liveCount_other" } } } });
  });

  it("personne n'est connecté : rien ne s'ouvre ; une session arrive, elle s'ouvre", async () => {
    env.mode = null;
    const { runtime, mirror } = await fresh();
    runtime.followEngineOffline();
    await runtime.whenOfflineReady();
    expect(types()).not.toContain("engineOpen");
    env.mode = "server";
    env.onSession?.({ identity: true });
    await runtime.whenOfflineReady();
    expect(mirror.entriesOf("compte")).toHaveLength(1);
  });

  it("une base qui refuse n'est pas une base vide pour toujours : la demande suivante la rouvre", async () => {
    env.opens = false;
    const { runtime, mirror } = await fresh();
    runtime.followEngineOffline();
    await runtime.whenOfflineReady();
    expect(mirror.entriesOf("compte")).toEqual([]);
    env.opens = true;
    await runtime.whenOfflineReady();
    expect(mirror.entriesOf("compte")).toHaveLength(1);
  });

  it("au lancement, le moteur reprend la session après l'ouverture refusée : la base s'ouvre sans qu'on demande rien", async () => {
    env.opens = false;
    const { runtime, mirror } = await fresh();
    const shown: number[] = [];
    runtime.subscribeOfflineChanged(() => shown.push(mirror.entriesOf("compte").length));
    runtime.followEngineOffline();
    // La première ouverture est encore en route quand la session arrive.
    env.listener?.({ domain: "session", type: "changed", session: { mode: "server" } });
    await flush();
    env.opens = true;
    env.listener?.({ domain: "session", type: "changed", session: { mode: "server" } });
    await flush();
    await flush();
    expect(mirror.entriesOf("compte")).toHaveLength(1);
    expect(shown).toEqual([1]);
    // Ouverte : une session redite ne rouvre rien, et une déconnexion non plus.
    const asked = env.asked.filter(({ type }) => type === "engineOpen").length;
    env.listener?.({ domain: "session", type: "changed", session: { mode: "server" } });
    env.listener?.({ domain: "session", type: "changed", session: null });
    await flush();
    expect(env.asked.filter(({ type }) => type === "engineOpen")).toHaveLength(asked);
  });

  it("un changement annoncé par le moteur : la liste est relue AVANT que les écrans soient prévenus", async () => {
    const { runtime, mirror } = await fresh();
    runtime.followEngineOffline();
    await runtime.whenOfflineReady();
    const seen: number[] = [];
    runtime.subscribeOfflineChanged(() => seen.push(mirror.entriesOf("compte").length));
    env.asked = [];
    env.listener?.({ domain: "offline", type: "changed" });
    await flush();
    await flush();
    expect(types()).toEqual(["list", "engineStatus", "diskUsage", "transferSettings", "surface", "onDevice"]);
    expect(seen).toEqual([1]);
  });
});
