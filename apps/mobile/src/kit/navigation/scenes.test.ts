import { describe, expect, it } from "vitest";
import { dropScenes, reconcileScenes, STILL, topScene, type Scene } from "./scenes";

const r = (key: string) => ({ key, name: key });
const routes = (...keys: string[]) => keys.map(r);
const show = (scenes: readonly Scene<{ key: string; name: string }>[]) =>
  scenes.map((s) => (s.role === "live" ? s.route.key : `${s.route.key}:${s.role}`)).join(" ");
const start = (...keys: string[]) => reconcileScenes([], routes(...keys)).scenes;

describe("les écrans montrés pendant un changement", () => {
  it("au premier rendu, tout est posé", () => {
    const { scenes, change } = reconcileScenes([], routes("tabs", "media"));
    expect(show(scenes)).toBe("tabs media");
    expect(change).toEqual(STILL);
  });
  it("ouvrir, puis refermer : l'écran qui part reste au-dessus jusqu'au bout", () => {
    const opened = reconcileScenes(start("tabs"), routes("tabs", "media"));
    expect(opened.change).toEqual({ opening: "media", replaces: false, closing: null });
    const closed = reconcileScenes(opened.scenes, routes("tabs"));
    expect(show(closed.scenes)).toBe("tabs media:leaving");
    expect(closed.change.closing).toBe("media");
    expect(topScene(closed.scenes)?.route.key).toBe("tabs");
    expect(show(dropScenes(closed.scenes, "media"))).toBe("tabs");
  });
  it("remplacer : l'ancien attend DESSOUS que le nouveau le couvre", () => {
    const { scenes, change } = reconcileScenes(start("tabs", "watch1"), routes("tabs", "watch2"));
    expect(show(scenes)).toBe("tabs watch1:covered watch2");
    expect(change).toEqual({ opening: "watch2", replaces: true, closing: null });
    expect(show(dropScenes(scenes, "watch2"))).toBe("tabs watch2");
  });
  it("remplacer la racine (vidéo, musique)", () => {
    expect(show(reconcileScenes(start("tabs"), routes("octave")).scenes)).toBe("tabs:covered octave");
  });
  it("rouvrir pendant qu'un écran se referme : le nouveau passe devant", () => {
    const leaving = reconcileScenes(start("tabs", "a"), routes("tabs")).scenes;
    expect(show(reconcileScenes(leaving, routes("tabs", "b")).scenes)).toBe("tabs a:leaving b");
  });
  it("tout refermer d'un coup : seul l'écran du dessus joue son retour", () => {
    const { scenes, change } = reconcileScenes(start("tabs", "a", "b", "c"), routes("tabs"));
    expect(show(scenes)).toBe("tabs c:leaving");
    expect(change.closing).toBe("c");
  });
  it("retirer une fiche SOUS la fiche ouverte ne joue rien (`useDetailChain`)", () => {
    const { scenes, change } = reconcileScenes(start("tabs", "media1", "media2"), routes("tabs", "media2"));
    expect(show(scenes)).toBe("tabs media2");
    expect(change).toEqual(STILL);
  });
  it("changer les paramètres d'un écran ne joue rien", () => {
    expect(reconcileScenes(start("tabs", "a"), routes("tabs", "a")).change).toEqual(STILL);
  });
  it("tout remplacer et empiler (page de la colonne d'iPad)", () => {
    const { scenes, change } = reconcileScenes(start("tabs", "watchlist"), routes("tabs", "favorites"));
    expect(show(scenes)).toBe("tabs watchlist:covered favorites");
    expect(change.replaces).toBe(true);
  });
});
