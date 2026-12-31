import { beforeEach, describe, expect, it, vi } from "vitest";
import { createCoreDoor, memoryHostStorage, type CoreHabit } from "@tentacle-tv/core";
import { notifyUserChange } from "../hooks/useUserId";
import { provideCoreDoor } from "./coreDoorStore";
import { getCoreFeatures } from "./coreFeatures";
import { coreHostStorage, getCoreSession, restoreCoreSession, sessionKeyWritten, setCoreLanguage, startCoreSession } from "./coreSession";
import { askOrRefuse } from "./data/askOrRefuse";
import { coreSessionCaughtUp } from "./sessionCatchUp";

/**
 * La session et les fonctions du cœur, suivies par l'app : le cœur relit la
 * session quand l'app l'écrit (et pas quand c'est lui), sa vue et l'état de
 * ses fonctions arrivent par ses évènements.
 */
const SESSION = { mode: "server", userId: "u1", userName: "Knaoxtest", isAdmin: false, serverUrl: "https://serveur.test", serverId: null, providers: ["jellyfin", "tentacle"] };

interface FakeCore {
  habit: CoreHabit;
  intents: Array<Record<string, unknown>>;
  emit(event: unknown): void;
  /** Ce que rend `session/restore`. */
  session: typeof SESSION | null;
}

function fakeCore(): FakeCore {
  let listener: (eventJson: string) => void = () => {};
  const core: FakeCore = {
    intents: [],
    session: SESSION,
    emit: (event) => listener(JSON.stringify(event)),
    habit: {
      start: async () => 0,
      dispatch: async (intentJson) => {
        const intent = JSON.parse(intentJson) as { domain: string; type: string };
        core.intents.push(intent);
        const data = intent.type === "restore" ? core.session : intent.type === "features" ? { settled: false, features: [] } : null;
        return JSON.stringify({ status: "ok", domain: intent.domain, type: intent.type, data });
      },
      subscribe: (next) => {
        listener = next;
      },
    },
  };
  return core;
}

// La route vers Jellyfin se relit avec la session : ses questions ont leurs propres tests (`routedFetch.test.ts`).
const types = (core: FakeCore): string[] =>
  core.intents.map((intent) => `${String(intent.domain)}/${String(intent.type)}`).filter((type) => type !== "session/jellyfinRoute");
const flush = async (): Promise<void> => {
  await new Promise((resolve) => setTimeout(resolve, 5));
};

let core: FakeCore;

beforeEach(async () => {
  core = fakeCore();
  await provideCoreDoor(createCoreDoor(core.habit));
  await flush();
  core.intents.length = 0;
});

describe("la session du cœur, au pas de celle de l'app", () => {
  // En premier : l'état du module dure tout le fichier, et le cas d'après démarre la session.
  it("tant que personne ne s'en sert, rien de ce que l'app écrit ne fait relire le cœur", async () => {
    sessionKeyWritten("tentacle_token");
    notifyUserChange();
    setCoreLanguage("en");
    await flush();
    expect(types(core)).toEqual([]);
  });

  it("au démarrage : les réglages (adresse du serveur, langue) AVANT la relecture", async () => {
    expect(await startCoreSession({ serverUrl: "https://serveur.test", language: "fr" })).toEqual(SESSION);
    expect(core.intents.filter((intent) => intent.type !== "jellyfinRoute")).toEqual([
      { domain: "session", type: "configure", serverUrl: "https://serveur.test", language: "fr", requestTimeoutMs: null, offline: null },
      { domain: "session", type: "restore" },
    ]);
    expect(getCoreSession()).toEqual(SESSION);
    // Les réglages ne repartent pas à chaque relecture.
    await restoreCoreSession();
    expect(types(core).slice(2)).toEqual(["session/restore"]);
  });

  it("l'app écrit le jeton puis le compte : UNE relecture ; une clé sans rapport : aucune", async () => {
    sessionKeyWritten("tentacle_token");
    sessionKeyWritten("tentacle_user");
    sessionKeyWritten("tentacle_theme_mode");
    await flush();
    expect(types(core)).toEqual(["session/restore"]);
  });

  it("ce que le CŒUR écrit par le stockage de l'app ne provoque pas de relecture", async () => {
    const app = memoryHostStorage();
    const watched = { ...app, setItem: (key: string, value: string) => (app.setItem(key, value), sessionKeyWritten(key)), removeItem: (key: string) => (app.removeItem(key), sessionKeyWritten(key)) };
    const forCore = coreHostStorage(watched);
    await forCore.setItem("tentacle_user", "{}");
    await forCore.removeItem("tentacle_token");
    await flush();
    expect(core.intents).toEqual([]);
    expect(app.entries()).toEqual({ tentacle_user: "{}" });
    // La même écriture, faite par l'app : le cœur relit.
    watched.setItem("tentacle_user", "{}");
    await flush();
    expect(types(core)).toEqual(["session/restore"]);
  });

  it("la TV change de profil : la relecture attend que le stockage l'ait pris, et une question attend la relecture", async () => {
    let land = (): void => {};
    sessionKeyWritten("tentacle_token", new Promise<void>((resolve) => { land = resolve; }));
    sessionKeyWritten("tentacle_user");
    notifyUserChange();
    const asked = askOrRefuse({ domain: "library", type: "navBar" } as never);
    await flush();
    expect(types(core)).toEqual([]);
    land();
    await asked;
    expect(types(core)).toEqual(["session/restore", "library/navBar"]);
    await coreSessionCaughtUp();
  });

  it("une clé écrite pendant la relecture en vaut une de plus", async () => {
    sessionKeyWritten("tentacle_token");
    await new Promise((resolve) => setTimeout(resolve, 0));
    sessionKeyWritten("tentacle_user");
    await coreSessionCaughtUp();
    expect(types(core).length).toBeGreaterThan(0);
    expect(types(core).at(-1)).toBe("session/restore");
    core.intents.length = 0;
    await flush();
    expect(types(core)).toEqual([]);
  });

  it("au lancement, si l'app le demande, les questions attendent la première relecture", async () => {
    void startCoreSession({ language: "fr" }, { questionsWait: true });
    await askOrRefuse({ domain: "library", type: "navBar" } as never);
    expect(types(core)).toEqual(["session/configure", "session/restore", "library/navBar"]);
  });

  it("le compte change côté TypeScript (`notifyUserChange`) : le cœur relit", async () => {
    core.session = null;
    notifyUserChange();
    await flush();
    expect(types(core)).toEqual(["session/restore"]);
    expect(getCoreSession()).toBeNull();
  });

  it("la vue suit `session/changed` ; une session DIRECTE que le cœur ferme est dite à l'app", async () => {
    core.emit({ domain: "session", type: "changed", session: { ...SESSION, mode: "direct", providers: ["jellyfin"] } });
    expect(getCoreSession()?.mode).toBe("direct");
    const told = vi.fn();
    const { onUserChange } = await import("../hooks/useUserId");
    const off = onUserChange(told);
    core.emit({ domain: "session", type: "expired" });
    off();
    expect(told).toHaveBeenCalledOnce();
  });

  it("une session de serveur que le cœur croit morte ne déconnecte personne : c'est celle de l'app", async () => {
    core.emit({ domain: "session", type: "changed", session: SESSION });
    const told = vi.fn();
    const { onUserChange } = await import("../hooks/useUserId");
    const off = onUserChange(told);
    core.emit({ domain: "session", type: "expired" });
    off();
    expect(told).not.toHaveBeenCalled();
  });
});

describe("les fonctions du cœur", () => {
  it("rien d'établi tant que le cœur n'a rien dit ; puis son état, et chaque annonce", async () => {
    expect(getCoreFeatures().settled).toBe(false);
    core.emit({ domain: "capabilities", type: "changed", settled: true, features: [
      { key: "library.home", available: true, provider: "jellyfin" },
      { key: "reco.trending", available: false, provider: null },
    ] });
    const features = getCoreFeatures();
    expect(features.settled).toBe(true);
    expect(features.byKey.get("library.home")).toEqual({ key: "library.home", available: true, provider: "jellyfin" });
    expect(features.byKey.get("reco.trending")?.available).toBe(false);
    expect(features.byKey.get("inconnue")).toBeUndefined();
  });

  it("sans cœur : aucune fonction, et c'est un fait", async () => {
    await provideCoreDoor(null);
    expect(getCoreFeatures()).toEqual({ settled: true, byKey: new Map() });
  });
});
