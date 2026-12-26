import { beforeEach, describe, expect, it, vi } from "vitest";
import type { RNStorageAdapter } from "../storage/RNStorageAdapter";

type Listener = (event: Record<string, unknown>) => void;

/** Un moteur en mémoire : il écrit ses clés, prévient, puis répond — dans cet ordre, comme le vrai. */
const engine = vi.hoisted(() => ({
  keys: new Map<string, string>(),
  listeners: new Set<(event: Record<string, unknown>) => void>(),
  asked: [] as Array<Record<string, unknown>>,
  answer: (_intent: Record<string, unknown>): unknown => ({ ok: true, data: null }),
  door: true,
  ready: [] as Array<(door: unknown) => void>,
}));

vi.mock("@tentacle-tv/api-client", () => ({
  askCore: async (_door: unknown, intent: Record<string, unknown>) => {
    engine.asked.push(intent);
    return engine.answer(intent);
  },
  whenCoreDoorSettled: async () => (engine.door ? {} : null),
  onCoreDoorReady: (attach: (door: unknown) => void) => engine.ready.push(attach),
  provideDirectMark: vi.fn(),
  directMarkWritten: vi.fn(),
  startCoreSession: vi.fn(async () => null),
}));

const USER = JSON.stringify({ Id: "u1", Name: "Knaoxtest" });

function appStorage(): RNStorageAdapter & { memory: Map<string, string>; missing: boolean } {
  const memory = new Map(engine.keys);
  return {
    memory,
    missing: false,
    getItem: (key: string) => memory.get(key) ?? null,
    followEngine: () => {
      memory.clear();
      for (const [key, value] of engine.keys) memory.set(key, value);
    },
    readMissingSecrets: async function () { return (this as { missing: boolean }).missing; },
    clear: vi.fn(() => memory.clear()),
  } as unknown as RNStorageAdapter & { memory: Map<string, string>; missing: boolean };
}

const emit: Listener = (event) => engine.listeners.forEach((listener) => listener({ domain: "session", ...event }));
const opened = (): void => {
  for (const [key, value] of [["tentacle_server_url", "https://tv.example"], ["tentacle_token", "jeton"], ["tentacle_user", USER]] as const) engine.keys.set(key, value);
  emit({ type: "changed", session: { mode: "server" } });
};

beforeEach(() => {
  vi.clearAllMocks();
  vi.resetModules();
  engine.keys.clear();
  engine.listeners.clear();
  engine.asked = [];
  engine.ready = [];
  engine.door = true;
  engine.answer = () => ({ ok: true, data: null });
});

async function open() {
  const session = await import("./engineSession");
  const app = await import("./appSession");
  const storage = appStorage();
  session.openSession(storage);
  session.followEngineSession("fr");
  for (const attach of engine.ready) attach({ subscribe: (listener: Listener) => engine.listeners.add(listener) });
  return { ...session, ...app, storage };
}

describe("se connecter par un serveur", () => {
  it("la session est là au retour du geste, et le jeton n'est passé par aucune réponse", async () => {
    const { signInToServer, getAppSession } = await open();
    engine.answer = () => {
      opened();
      return { ok: true, data: { mode: "server" } };
    };
    await signInToServer("Knaoxtest", "secret");
    expect(engine.asked).toEqual([{ domain: "session", type: "loginServer", serverUrl: null, username: "Knaoxtest", password: "secret" }]);
    expect(getAppSession()).toMatchObject({ mode: "server", token: "jeton", userId: "u1" });
  });

  it("un refus du serveur rejette avec son statut et sa raison ; une panne, avec le code du moteur — sans que l'un déteigne sur l'autre", async () => {
    const { signInToServer } = await open();
    const refusal = { message: "", code: "account_max_sessions", maxSessions: 3 };
    engine.answer = () => {
      emit({ type: "loginRefused", status: 403, refusal });
      return { ok: false, code: "account_refused" };
    };
    await expect(signInToServer("a", "b")).rejects.toMatchObject({ status: 403, body: refusal });
    engine.answer = () => ({ ok: false, code: "tls" });
    await expect(signInToServer("a", "b")).rejects.toMatchObject({ code: "tls" });
    engine.door = false;
    await expect(signInToServer("a", "b")).rejects.toMatchObject({ code: "no_core" });
  });
});

describe("ce que le moteur dit de la session", () => {
  it("une fin confirmée ferme la session et se retient pour l'écran de connexion, jusqu'au changement de serveur", async () => {
    engine.keys.set("tentacle_server_url", "https://tv.example");
    const { getAppSession, leaveServer } = await open();
    const { isSessionExpired } = await import("../auth/sessionState");
    opened();
    engine.keys.delete("tentacle_token");
    engine.keys.delete("tentacle_user");
    emit({ type: "expired" });
    emit({ type: "changed", session: null });
    expect(isSessionExpired()).toBe(true);
    expect(getAppSession()).toMatchObject({ mode: null, serverUrl: "https://tv.example" });
    await leaveServer();
    expect(isSessionExpired()).toBe(false);
  });

  it("l'adresse d'un autre serveur l'oublie aussi ; la même, non", async () => {
    engine.keys.set("tentacle_server_url", "https://tv.example");
    const { chooseServer } = await open();
    const { isSessionExpired } = await import("../auth/sessionState");
    opened();
    emit({ type: "expired" });
    await chooseServer("https://tv.example");
    expect(isSessionExpired()).toBe(true);
    await chooseServer("https://autre.example");
    expect(isSessionExpired()).toBe(false);
  });

  it("un changement prévient ceux qui montrent le compte ; un évènement d'un autre domaine, personne", async () => {
    await open();
    const { subscribeStoredUser } = await import("../auth/storedUser");
    const listener = vi.fn();
    subscribeStoredUser(listener);
    engine.listeners.forEach((told) => told({ domain: "octave", type: "changed" }));
    expect(listener).not.toHaveBeenCalled();
    opened();
    expect(listener).toHaveBeenCalledTimes(1);
  });
});

describe("devant, derrière", () => {
  it("l'app le dit au moteur ; un jeton resté sous clé rouvre la session au retour", async () => {
    const { setAppActive, getAppSession, storage } = await open();
    const { startCoreSession } = await import("@tentacle-tv/api-client");
    await setAppActive(false);
    await setAppActive(true);
    expect(engine.asked).toEqual([{ domain: "session", type: "appActive", active: false }, { domain: "session", type: "appActive", active: true }]);
    expect(startCoreSession).toHaveBeenCalledTimes(1);
    for (const [key, value] of [["tentacle_server_url", "https://tv.example"], ["tentacle_token", "jeton"], ["tentacle_user", USER]] as const) engine.keys.set(key, value);
    storage.followEngine();
    storage.missing = true;
    await setAppActive(true);
    expect(startCoreSession).toHaveBeenCalledTimes(2);
    expect(getAppSession().mode).toBe("server");
  });
});

it("quitter une session directe ramène à la connexion de CE Jellyfin ; quitter le serveur, au choix", async () => {
  for (const [key, value] of [["tentacle_token", "jeton"], ["tentacle_user", USER], ["tentacle_direct_session", '{"baseUrl":"https://jf.example","deviceId":"d"}']] as const) engine.keys.set(key, value);
  const { signOut, leaveServer, getAppSession } = await open();
  const { getJellyfinTarget } = await import("../auth/entry/jellyfinTarget");
  expect(getAppSession().mode).toBe("direct");
  engine.answer = () => {
    engine.keys.clear();
    return { ok: true, data: null };
  };
  await signOut();
  expect(getJellyfinTarget()?.baseUrl).toBe("https://jf.example");
  await leaveServer();
  expect(getJellyfinTarget()).toBeNull();
  // Sans session, rien à déconnecter ; en direct, le compte d'abord.
  expect(engine.asked.map(({ type }) => type)).toEqual(["logout", "changeServer"]);
});

it("« Vider le cache » ferme la session du moteur, oublie ses comptes, puis efface", async () => {
  opened();
  const { forgetEverything, getAppSession, storage } = await open();
  expect(getAppSession().mode).toBe("server");
  engine.answer = ({ type }) => {
    if (type === "changeServer") engine.keys.clear();
    return { ok: true, data: null };
  };
  await forgetEverything();
  expect(engine.asked.map(({ type }) => type)).toEqual(["changeServer", "directForgetAll"]);
  expect(storage.clear).toHaveBeenCalledTimes(1);
  expect(getAppSession()).toMatchObject({ mode: null, serverUrl: null });
});
