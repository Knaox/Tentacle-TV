import { describe, expect, it } from "vitest";
import { resolveAuthRoute } from "./authRoute";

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
