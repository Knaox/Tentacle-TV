import { describe, expect, it } from "vitest";
import { clearedStack, resolveAuthRoute } from "./authRoute";

const SERVER = "https://tv.example";
const NOBODY = { mode: null, serverUrl: null } as const;
const CHOSEN = { mode: null, serverUrl: SERVER } as const;
const OPEN = { mode: "server", serverUrl: SERVER } as const;
const DIRECT = { mode: "direct", serverUrl: null } as const;

describe("resolveAuthRoute", () => {
  it("envoie au choix du serveur tant qu'il n'y a pas d'adresse", () => {
    expect(resolveAuthRoute({ segments: [], session: NOBODY, jellyfinChosen: false })).toBe("/(auth)/server-setup");
    expect(resolveAuthRoute({ segments: ["(auth)", "login"], session: NOBODY, jellyfinChosen: false })).toBe("/(auth)/server-setup");
    expect(resolveAuthRoute({ segments: ["(auth)", "server-setup"], session: NOBODY, jellyfinChosen: false })).toBeNull();
  });

  it("un Jellyfin choisi, sans serveur Tentacle : la connexion, pas le choix du serveur", () => {
    expect(resolveAuthRoute({ segments: ["(tabs)"], session: NOBODY, jellyfinChosen: true })).toBe("/(auth)/login");
    expect(resolveAuthRoute({ segments: ["(auth)", "server-setup"], session: NOBODY, jellyfinChosen: true })).toBe("/(auth)/login");
    expect(resolveAuthRoute({ segments: ["(auth)", "login"], session: NOBODY, jellyfinChosen: true })).toBeNull();
  });

  it("un QR code visé avant toute connexion mène à la connexion rapide de l'entrée, avec ou sans serveur", () => {
    for (const session of [NOBODY, CHOSEN]) {
      expect(resolveAuthRoute({ segments: ["quick-connect"], session, jellyfinChosen: false, linkWaits: true })).toBe("/(auth)/quick-connect");
      expect(resolveAuthRoute({ segments: ["(auth)", "quick-connect"], session, jellyfinChosen: false })).toBeNull();
    }
    // La session a fini pendant qu'on validait un appareil : la connexion, comme de partout.
    expect(resolveAuthRoute({ segments: ["quick-connect"], session: CHOSEN, jellyfinChosen: false })).toBe("/(auth)/login");
    // Connecté : la page de l'entrée cède à l'accueil, celle de l'app reste.
    expect(resolveAuthRoute({ segments: ["(auth)", "quick-connect"], session: OPEN, jellyfinChosen: false })).toBe("/(tabs)");
    expect(resolveAuthRoute({ segments: ["quick-connect"], session: OPEN, jellyfinChosen: false, linkWaits: true })).toBeNull();
  });

  it("ouvre l'accueil d'une session, par un serveur ou en direct", () => {
    for (const session of [OPEN, DIRECT]) {
      expect(resolveAuthRoute({ segments: ["(auth)", "login"], session, jellyfinChosen: false })).toBe("/(tabs)");
      expect(resolveAuthRoute({ segments: ["(tabs)"], session, jellyfinChosen: false })).toBeNull();
      expect(resolveAuthRoute({ segments: ["media", "x"], session, jellyfinChosen: false })).toBeNull();
    }
  });

  it("renvoie à la connexion sans session, et laisse libre dans le groupe d'authentification", () => {
    expect(resolveAuthRoute({ segments: ["(tabs)"], session: CHOSEN, jellyfinChosen: false })).toBe("/(auth)/login");
    for (const screen of ["login", "register", "forgot-password", "server-setup"]) {
      expect(resolveAuthRoute({ segments: ["(auth)", screen], session: CHOSEN, jellyfinChosen: false })).toBeNull();
    }
  });
});

describe("clearedStack", () => {
  const app = (...names: string[]) => ({ routes: [{ name: "__root", state: { key: "stack-1", routes: names.map((name) => ({ name })) } }] });

  it("ne laisse aucune page du compte sous la connexion", () => {
    expect(clearedStack(app("(tabs)", "settings/devices"), "/(auth)/login")).toEqual({
      type: "RESET",
      target: "stack-1",
      payload: { index: 0, routes: [{ name: "(auth)", state: { index: 0, routes: [{ name: "login" }] } }] },
    });
  });

  it("un seul écran, ou une pile pas encore née : la route se remplace", () => {
    expect(clearedStack(app("(tabs)"), "/(auth)/login")).toBeNull();
    expect(clearedStack(undefined, "/(auth)/login")).toBeNull();
    expect(clearedStack({ routes: [{}] }, "/(auth)/login")).toBeNull();
  });
});
