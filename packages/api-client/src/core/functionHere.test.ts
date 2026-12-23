import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createCoreDoor, type CoreHabit } from "@tentacle-tv/core";
import { provideCoreDoor } from "./coreDoorStore";
import { restoreCoreSession } from "./coreSession";
import { inDirectSession, provideDirectMark } from "./directSession";
import { functionHere, SERVER_ONLY_FUNCTIONS } from "./functionHere";

/**
 * « Cette fonction existe-t-elle ici ? » — en session directe, ce que seul le
 * serveur Tentacle rend n'existe pas ; avec un serveur, ou sans cœur, rien ne
 * change (les gardes d'aujourd'hui décident seules).
 */
const DIRECT = { mode: "direct", userId: "u1", userName: "Knaoxtest", isAdmin: false, serverUrl: "http://jellyfin.test", serverId: "s1", providers: ["jellyfin", "local"] };
const SERVER = { ...DIRECT, mode: "server", serverUrl: "https://serveur.test", providers: ["tentacle", "jellyfin", "local"] };
const FEATURES = [
  { key: "library.home", available: true, provider: "jellyfin" },
  { key: "library.personalRating", available: false, provider: null },
  { key: "discovery.trailerPreview", available: false, provider: null },
];

function fakeCore(session: typeof DIRECT | null): CoreHabit {
  return {
    start: async () => 0,
    dispatch: async (intentJson) => {
      const intent = JSON.parse(intentJson) as { domain: string; type: string };
      const data = intent.type === "restore" ? session : intent.type === "features" ? { settled: true, features: FEATURES } : null;
      return JSON.stringify({ status: "ok", domain: intent.domain, type: intent.type, data });
    },
    subscribe: () => {},
  };
}

async function coreWith(session: typeof DIRECT | null): Promise<void> {
  await provideCoreDoor(createCoreDoor(fakeCore(session)));
  await restoreCoreSession();
  await new Promise((resolve) => setTimeout(resolve, 5));
}

beforeEach(() => provideDirectMark(() => false));
afterEach(async () => {
  await provideCoreDoor(null);
  await restoreCoreSession();
});

describe("functionHere — ce que le mode en cours sait rendre", () => {
  it("sans cœur ni marque : tout est là, comme aujourd'hui", () => {
    expect(inDirectSession()).toBe(false);
    for (const key of SERVER_ONLY_FUNCTIONS) expect(functionHere(key)).toBe(true);
    expect(functionHere("library.personalRating")).toBe(true);
  });

  it("avec un serveur Tentacle : tout est là, même ce que le cœur dit indisponible — ses gardes d'aujourd'hui décident", async () => {
    await coreWith(SERVER);
    expect(inDirectSession()).toBe(false);
    expect(functionHere("notifications.inbox")).toBe(true);
    expect(functionHere("discovery.trailerPreview")).toBe(true);
  });

  it("en direct : ce que seul le serveur rend n'existe pas, ce que le cœur déclare suit son état", async () => {
    await coreWith(DIRECT);
    expect(inDirectSession()).toBe(true);
    for (const key of SERVER_ONLY_FUNCTIONS) expect(functionHere(key)).toBe(false);
    expect(functionHere("library.personalRating")).toBe(false);
    expect(functionHere("discovery.trailerPreview")).toBe(false);
  });

  it("au démarrage, avant que le cœur ait relu la session : la marque du stockage fait foi", () => {
    provideDirectMark(() => true);
    expect(inDirectSession()).toBe(true);
    expect(functionHere("account.serverPreferences")).toBe(false);
  });

  it("le cœur l'emporte sur la marque dès qu'il a une session", async () => {
    provideDirectMark(() => true);
    await coreWith(SERVER);
    expect(inDirectSession()).toBe(false);
  });

  it("les clés sont uniques et s'écrivent domaine.fonction", () => {
    expect(new Set(SERVER_ONLY_FUNCTIONS).size).toBe(SERVER_ONLY_FUNCTIONS.length);
    for (const key of SERVER_ONLY_FUNCTIONS) expect(key).toMatch(/^[a-zA-Z]+\.[a-zA-Z]+$/);
  });
});
