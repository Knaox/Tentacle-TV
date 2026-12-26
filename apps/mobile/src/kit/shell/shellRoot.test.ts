import { describe, expect, it } from "vitest";
import { shellRootOf } from "./shellRoot";

const tabs = (index: number) => ({ name: "(tabs)", state: { index, routes: [{ name: "index" }, { name: "libraries" }] } });

describe("la coquille de l'écran regardé", () => {
  it("l'onglet reste celui qu'on avait quand une page le recouvre", () => {
    expect(shellRootOf({ index: 0, routes: [tabs(1)] })).toEqual({ mode: "films", tab: "libraries", stacked: false });
    expect(shellRootOf({ index: 1, routes: [tabs(1), { name: "media/[itemId]" }] })).toEqual({ mode: "films", tab: "libraries", stacked: true });
  });

  it("Octave, qu'il soit la base ou posé sur les films par un lien", () => {
    expect(shellRootOf({ index: 0, routes: [{ name: "octave" }] }).mode).toBe("music");
    expect(shellRootOf({ index: 1, routes: [tabs(0), { name: "octave" }] })).toMatchObject({ mode: "music", stacked: false });
    expect(shellRootOf({ index: 1, routes: [{ name: "octave" }, { name: "settings/index" }] })).toMatchObject({ mode: "music", stacked: true });
  });

  it("une page ouverte sans rien dessous compte pour l'accueil des films", () => {
    expect(shellRootOf({ index: 0, routes: [{ name: "media/[itemId]" }] })).toEqual({ mode: "films", tab: "index", stacked: false });
    expect(shellRootOf({ index: 0, routes: [{ name: "(tabs)" }] }).tab).toBe("index");
  });
});
