import { describe, expect, it } from "vitest";
import { isMine, shellRootOf } from "./shellRoot";

const tabs = (index: number) => ({ name: "(tabs)", state: { index, routes: [{ name: "index" }, { name: "libraries" }] } });

describe("la coquille de l'écran regardé", () => {
  it("l'onglet reste celui qu'on avait quand une page le recouvre", () => {
    expect(shellRootOf({ index: 0, routes: [tabs(1)] })).toEqual({ mode: "films", tab: "libraries", stacked: false });
    expect(shellRootOf({ index: 1, routes: [tabs(1), { name: "media/[itemId]" }] })).toEqual({ mode: "films", tab: "libraries", stacked: true });
  });

  it("une bibliothèque allume « Bibliothèque », d'où qu'on l'ouvre", () => {
    expect(shellRootOf({ index: 1, routes: [tabs(0), { name: "library/[libraryId]" }] }).tab).toBe("libraries");
    expect(shellRootOf({ index: 2, routes: [tabs(0), { name: "favorites" }, { name: "library/[libraryId]" }] }).tab).toBe("libraries");
    expect(shellRootOf({ index: 1, routes: [tabs(0), { name: "favorites" }, { name: "library/[libraryId]" }] }).tab).toBe("index");
  });

  it("la famille et les personnages allument « Moi », comme le dit leur retour", () => {
    expect(shellRootOf({ index: 1, routes: [tabs(0), { name: "family" }] }).tab).toBe("profile");
    expect(shellRootOf({ index: 2, routes: [tabs(0), { name: "library/[libraryId]" }, { name: "avatars" }] }).tab).toBe("profile");
    expect(shellRootOf({ index: 0, routes: [{ name: "family" }] }).tab, "un lien à froid").toBe("profile");
    expect(["/family", "/settings/devices", "/profile", "/", "/library/a"].map(isMine)).toEqual([true, true, true, false, false]);
  });

  it("Octave, qu'il soit la base ou posé sur les films par un lien", () => {
    expect(shellRootOf({ index: 0, routes: [{ name: "octave" }] }).mode).toBe("music");
    expect(shellRootOf({ index: 1, routes: [tabs(0), { name: "octave" }] })).toMatchObject({ mode: "music", stacked: false });
    expect(shellRootOf({ index: 1, routes: [{ name: "octave" }, { name: "settings/index" }] })).toMatchObject({ mode: "music", stacked: true });
  });

  it("un lien vers une page de films, reçu dans Octave, porte la barre des films", () => {
    const over = (...names: string[]) => shellRootOf({ index: names.length, routes: [{ name: "octave" }, ...names.map((name) => ({ name }))] });
    expect(over("library/[libraryId]")).toEqual({ mode: "films", tab: "libraries", stacked: true });
    expect(over("person/[personId]", "media/[itemId]")).toEqual({ mode: "films", tab: "index", stacked: true });
    // Les réglages ouverts depuis la musique restent chez elle.
    expect(over("settings/index").mode).toBe("music");
    // Revenu en arrière : la barre d'Octave.
    expect(shellRootOf({ index: 0, routes: [{ name: "octave" }, { name: "watchlist" }] }).mode).toBe("music");
  });

  it("une page ouverte sans rien dessous compte pour l'accueil des films", () => {
    expect(shellRootOf({ index: 0, routes: [{ name: "media/[itemId]" }] })).toEqual({ mode: "films", tab: "index", stacked: false });
    expect(shellRootOf({ index: 0, routes: [{ name: "(tabs)" }] }).tab).toBe("index");
  });
});
