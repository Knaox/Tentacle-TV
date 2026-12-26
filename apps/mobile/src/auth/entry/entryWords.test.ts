import { describe, expect, it, vi } from "vitest";
import type { ConnectIdentified } from "@tentacle-tv/core/generated/ConnectIdentified";

vi.mock("@/problems/signInMessage", () => ({ signInErrorText: (error: { code?: string }) => `[${error.code}]` }));

import { EngineRefusal } from "../signInFailure";
import { addressFailureText, directFailureText, hostOf, registerFailureText } from "./entryWords";

/** La clé, et ses valeurs : ce que l'écran traduirait. */
const t = (key: string, values?: Record<string, string | number>): string => (values ? `${key} ${JSON.stringify(values)}` : key);
const nothing: ConnectIdentified = {
  kind: "unknown", url: null, jellyfin: null, tentacleErrorKey: null, tentacleErrorStatus: null, jellyfinProblem: null,
  cause: "serverUnreachable", tried: [], minVersion: "10.10.0", directOffered: true,
};

describe("une adresse qui n'a rien donné", () => {
  it("un Jellyfin trop ancien dit sa version et celle qu'il faut ; un Jellyfin qui démarre, de patienter", () => {
    expect(addressFailureText({ ...nothing, jellyfinProblem: { cause: "jellyfin_too_old", version: "10.9.11" } }, t)).toBe('pairing:directTooOld {"version":"10.9.11","min":"10.10.0"}');
    expect(addressFailureText({ ...nothing, jellyfinProblem: { cause: "jellyfin_starting", version: null } }, t)).toBe("pairing:directStarting");
  });

  it("là où le direct existe, rien ne parle d'un serveur Tentacle à installer ; sans lui, la cause et quoi faire", () => {
    expect(addressFailureText(nothing, t)).toBe("auth:cannotReachServer");
    expect(addressFailureText({ ...nothing, cause: "notTentacle" }, t)).toBe("auth:serverNotFoundRetry");
    expect(addressFailureText({ ...nothing, directOffered: false, cause: "notTentacle" }, t)).toMatch(/^errors:reasonNotTentacle/);
    // Un certificat refusé se dit dans les deux cas : c'est ce que l'administrateur doit corriger.
    expect(addressFailureText({ ...nothing, cause: "certificate" }, t)).toMatch(/^errors:reasonCertificate/);
  });
});

describe("un refus, en mots", () => {
  it("la connexion en direct parle de Jellyfin ; un mot de passe faux se dit comme ailleurs", () => {
    expect(directFailureText(new EngineRefusal("account_refused"), t)).toBe("auth:directAccountRefused");
    for (const code of ["unreachable", "timeout", "jellyfin_unavailable"]) expect(directFailureText(new EngineRefusal(code), t)).toBe("auth:jellyfinUnavailable");
    expect(directFailureText(new EngineRefusal("invalid_credentials"), t)).toBe("[invalid_credentials]");
  });

  it("l'inscription : ce que le serveur nomme, sinon l'échec, sinon la panne", () => {
    expect(registerFailureText("username_taken", t)).toBe("auth:registerRefusal.username_taken");
    expect(registerFailureText("register_invalid", t)).toBe("auth:signUpRefused");
    expect(registerFailureText("account_creation_failed", t)).toBe("auth:signUpFailed");
    expect(registerFailureText("unreachable", t)).toBe("[unreachable]");
  });
});

it("l'hôte d'une adresse, sans son protocole ni son chemin", () => {
  expect([hostOf("https://tv.maison.fr/jellyfin"), hostOf("http://192.168.1.20:8096"), hostOf("maison")]).toEqual(["tv.maison.fr", "192.168.1.20:8096", "maison"]);
});
