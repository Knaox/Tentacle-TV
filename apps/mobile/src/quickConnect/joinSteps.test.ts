import { describe, expect, it } from "vitest";
import type { RapidCode } from "@tentacle-tv/core/generated/RapidCode";
import { joinStep, READING, type JoinEvent, type JoinStep } from "./joinSteps";

const joined = { serverName: "Maison", serverUrl: "https://tv.exemple.fr", expiresIn: 120 };
const code: RapidCode = { code: "482913", via: "server", expiresIn: 180, serverName: "Maison", link: "x", qr: null };
const play = (...events: JoinEvent[]): JoinStep => events.reduce(joinStep, READING);

describe("se connecter par un code", () => {
  it("lire un code : l'autre confirme, la session s'ouvre, et rien n'en ramène", () => {
    const waiting = play({ type: "join" }, { type: "joined", joined, now: 1_000 });
    expect(waiting).toEqual({ kind: "waiting", joined, until: 121_000 });
    const opening = joinStep(waiting, { type: "state", state: "approved" });
    expect(opening).toEqual({ kind: "opening" });
    expect(joinStep(opening, { type: "read" })).toEqual({ kind: "opening" });
    expect(joinStep(opening, { type: "state", state: "expired" })).toEqual({ kind: "opening" });
  });

  it("refusé, expiré ou échoué : on revient au viseur, et l'écran dit pourquoi", () => {
    for (const state of ["denied", "expired", "failed"] as const) {
      expect(play({ type: "join" }, { type: "joined", joined, now: 0 }, { type: "state", state })).toEqual({ kind: "reading", said: { state } });
    }
    expect(play({ type: "join" }, { type: "refused", said: { refusal: "rapid_code_used" } })).toEqual({ kind: "reading", said: { refusal: "rapid_code_used" } });
    expect(play({ type: "join" }, { type: "read" })).toEqual(READING);
  });

  it("montrer un code : il expire sur place, avec de quoi en demander un autre", () => {
    const showing = play({ type: "ask" }, { type: "shown", code, now: 0 });
    expect(showing).toEqual({ kind: "showing", code, until: 180_000 });
    expect(joinStep(showing, { type: "state", state: "expired" })).toEqual({ kind: "over", said: { state: "expired" } });
    expect(play({ type: "ask" }, { type: "refused", said: { refusal: "rapid_unavailable" } })).toEqual({ kind: "over", said: { refusal: "rapid_unavailable" } });
  });

  it("un lien venu du système attend un appui, et se quitte sans rien demander", () => {
    const invited = play({ type: "invited", link: "lien", serverUrls: ["https://tv.exemple.fr"] });
    expect(invited).toEqual({ kind: "invited", link: "lien", serverUrls: ["https://tv.exemple.fr"] });
    expect(joinStep(invited, { type: "state", state: "expired" })).toEqual(invited);
    expect(joinStep(invited, { type: "read" })).toEqual(READING);
    expect(joinStep(invited, { type: "join" })).toEqual({ kind: "joining" });
  });

  it("une réponse arrivée trop tard ne change plus rien", () => {
    // On a quitté le code montré pour le viseur, puis sa réponse arrive.
    expect(play({ type: "ask" }, { type: "read" }, { type: "shown", code, now: 0 })).toEqual(READING);
    expect(play({ type: "join" }, { type: "read" }, { type: "joined", joined, now: 0 })).toEqual(READING);
    expect(play({ type: "state", state: "expired" })).toEqual(READING);
  });
});
