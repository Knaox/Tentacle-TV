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
  it("le remplaçant se referme avant d'avoir fini de s'ouvrir : l'écran remplacé ne reste pas peint", () => {
    // « Qui regarde ? », « Gérer » touché pendant l'ouverture : Famille prend sa place, puis se referme aussitôt.
    const replaced = reconcileScenes(start("tabs", "who"), routes("tabs", "family"));
    expect(show(replaced.scenes)).toBe("tabs who:covered family");
    const closed = reconcileScenes(replaced.scenes, routes("tabs"));
    expect(show(closed.scenes)).toBe("tabs family:leaving");
    expect(show(dropScenes(closed.scenes, "family"))).toBe("tabs");
  });
  it("le remplaçant est retiré sous un autre, ou remplacé à son tour : personne ne reste derrière", () => {
    const replaced = reconcileScenes(start("tabs", "a"), routes("tabs", "b")).scenes;
    const under = reconcileScenes(reconcileScenes(replaced, routes("tabs", "b", "c")).scenes, routes("tabs", "c")).scenes;
    expect(show(under)).toBe("tabs c");
    const twice = reconcileScenes(replaced, routes("tabs", "c")).scenes;
    expect(show(twice)).toBe("tabs a:covered b:covered c");
    expect(show(dropScenes(twice, "c"))).toBe("tabs c");
  });
  it("quel que soit l'ordre des gestes, une fois tout fini il ne reste que l'état de la navigation", () => {
    // Ouvrir, remplacer, refermer, au hasard mais toujours le même, sans attendre la fin des mouvements.
    let seed = 7;
    const dice = (n: number) => { seed = (seed * 1103515245 + 12345) % 2147483648; return Math.floor(seed / 65536) % n; };
    for (let round = 0; round < 400; round++) {
      let stack = ["tabs"];
      let scenes = start("tabs");
      const moving = new Set<string>();
      for (let step = 0; step < 8; step++) {
        const fresh = `${round}-${step}`;
        const act = dice(4);
        if (act === 0 || stack.length === 1) stack = [...stack, fresh];
        else if (act === 1) stack = [...stack.slice(0, -1), fresh];
        else if (act === 2) stack = stack.slice(0, -1);
        else stack = ["tabs"];
        const next = reconcileScenes(scenes, routes(...stack));
        scenes = next.scenes;
        for (const key of [next.change.opening, next.change.closing]) if (key) moving.add(key);
        // Un mouvement sur deux a le temps de finir.
        if (dice(2)) for (const key of [...moving].slice(0, 1)) { scenes = dropScenes(scenes, key); moving.delete(key); }
      }
      for (const key of moving) scenes = dropScenes(scenes, key);
      expect(show(scenes)).toBe(stack.join(" "));
    }
  });
  it("tout remplacer et empiler (page de la colonne d'iPad)", () => {
    const { scenes, change } = reconcileScenes(start("tabs", "watchlist"), routes("tabs", "favorites"));
    expect(show(scenes)).toBe("tabs watchlist:covered favorites");
    expect(change.replaces).toBe(true);
  });
});
