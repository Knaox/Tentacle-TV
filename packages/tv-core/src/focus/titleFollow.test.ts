import { describe, expect, it } from "vitest";
import { createTitleFollow, heldIndex, TITLE_SETTLE_MS, type RowTitle } from "./titleFollow";

const films = (...ids: string[]): RowTitle[] => ids.map((id) => ({ id }));
const strip = (...ids: string[]) => new Map([["hero", films(...ids)]]);

/** Une page ouverte, le focus sur `key`. */
function open(rows: ReadonlyMap<string, readonly RowTitle[]>, key: string) {
  const follow = createTitleFollow();
  follow.update(rows, 0);
  expect(follow.focus(key, 0)).toBeNull();
  return follow;
}

describe("le focus suit un titre, jamais une place", () => {
  it("une lecture en échec, puis Retour : la réclamation déjà partie va au film essayé, remonté en tête", () => {
    const follow = open(strip("orgueil", "chevaliers", "irreversible"), "hero:1");
    // Retour : la page réclame sa dernière clé, sur ~200 ms…
    const target = follow.aim(follow.keyNow("hero:1")!);
    expect(target()).toBe("hero:1");
    // … et la liste se réordonne entre deux écritures.
    expect(follow.update(strip("chevaliers", "orgueil", "irreversible"), 1_050)).toBe("hero:primary");
    expect(target()).toBe("hero:primary");
    // Le focus que la plateforme pose à l'ancienne place n'est pas l'utilisateur : rendu au titre.
    expect(follow.focus("hero:1", 1_090)).toBe("hero:primary");
    expect(follow.focus("hero:primary", 1_180)).toBeNull();
    expect(follow.keyNow("hero:1")).toBe("hero:primary");
  });

  it("une vraie lecture : le film a gardé le focus en passant en tête ; la barre, puis DROITE, y ramènent", () => {
    const follow = open(strip("orgueil", "chevaliers", "irreversible"), "hero:1");
    follow.update(strip("chevaliers", "orgueil", "irreversible"), 9_000);
    // Aucun événement : la vue n'a pas bougé. La page retient toujours `hero:1`.
    expect(follow.keyNow("hero:1")).toBe("hero:primary");
  });

  it("de la cinquième, et d'au-delà : le même chemin", () => {
    const ids = ["a", "b", "c", "d", "lovely", "flight", "g", "h"];
    for (const [from, id] of [["hero:4", "lovely"], ["hero:7", "h"]] as const) {
      const follow = open(strip(...ids), from);
      const target = follow.aim(from);
      follow.update(strip(id, ...ids.filter((other) => other !== id)), 1_000);
      expect(target()).toBe("hero:primary");
      expect(follow.keyNow(from)).toBe("hero:primary");
    }
  });

  it("un film terminé quitte la bande : celui qui prend sa place, ou le dernier — et on le suit ensuite", () => {
    const follow = open(strip("a", "fini", "c"), "hero:1");
    expect(follow.update(strip("a", "c"), 1_000)).toBe("hero:1");
    expect(follow.focus("hero:1", 1_100)).toBeNull();
    follow.update(strip("c", "a"), 5_000);
    expect(follow.keyNow("hero:1")).toBe("hero:primary");
    const last = open(strip("a", "b", "fini"), "hero:2");
    expect(last.update(strip("a", "b"), 1_000)).toBe("hero:1");
  });

  it("relue deux fois : absent un instant, il est retrouvé", () => {
    const follow = open(strip("a", "chevaliers", "c"), "hero:1");
    follow.update(strip("a", "c"), 1_000);
    expect(follow.update(strip("chevaliers", "a", "c"), 1_400)).toBe("hero:primary");
  });

  it("une liste relue sans changement d'ordre ne réclame rien", () => {
    const follow = open(strip("a", "b", "c"), "hero:1");
    expect(follow.update(strip("a", "b", "c"), 1_000)).toBeNull();
    expect(follow.update(strip("a", "b", "c", "d"), 2_000)).toBeNull();
  });

  it("l'utilisateur reste le maître : un pas compte dès que la liste s'est posée", () => {
    const follow = open(strip("a", "b", "c"), "hero:1");
    follow.update(strip("b", "a", "c"), 1_000);
    expect(follow.focus("hero:1", 1_000 + TITLE_SETTLE_MS)).toBeNull();
    expect(follow.keyNow("hero:1")).toBe("hero:1");
    // Et tout de suite, s'il change de rangée.
    const other = createTitleFollow();
    const rows = new Map([["hero", films("a", "b")], ["watched", films("x", "y")]]);
    other.update(rows, 0);
    other.focus("hero:1", 0);
    other.update(new Map([["hero", films("b", "a")], ["watched", films("x", "y")]]), 1_000);
    expect(other.focus("watched:0", 1_010)).toBeNull();
    expect(other.keyNow("watched:0")).toBe("watched:0");
  });

  it("« Déjà vu » : revoir un titre le remet en tête, le focus avec lui", () => {
    const follow = open(new Map([["watched", films("a", "b", "c", "d")]]), "watched:3");
    const target = follow.aim("watched:3");
    expect(follow.update(new Map([["watched", films("d", "a", "b", "c")]]), 1_000)).toBe("watched:0");
    expect(target()).toBe("watched:0");
  });

  it("« Prochains épisodes » : l'épisode vu laisse la place au suivant de SA série, pas à la série d'à côté", () => {
    const follow = open(new Map([["nextUp", [{ id: "k1", group: "kassos" }, { id: "g3", group: "gto" }, { id: "s8", group: "spy" }]]]), "nextUp:2");
    const target = follow.aim("nextUp:2");
    const after = new Map([["nextUp", [{ id: "s9", group: "spy" }, { id: "k1", group: "kassos" }, { id: "g3", group: "gto" }]]]);
    expect(follow.update(after, 1_000)).toBe("nextUp:0");
    expect(target()).toBe("nextUp:0");
    expect(follow.keyNow("nextUp:2")).toBe("nextUp:0");
  });

  it("ailleurs dans la page, rien n'est retenu, et une clé reste elle-même", () => {
    const follow = open(strip("a", "b"), "hero:1");
    expect(follow.focus("time:slider", 100)).toBeNull();
    follow.update(strip("b", "a"), 200);
    expect(follow.keyNow("time:slider")).toBe("time:slider");
    expect(follow.keyNow("hero:1")).toBe("hero:1");
    expect(follow.keyNow(null)).toBeNull();
    expect(follow.aim("filter:remove")()).toBe("filter:remove");
  });

  it("la place d'un titre dans une liste vide ou raccourcie", () => {
    expect(heldIndex({ id: "x" }, 4, films("a", "b"))).toBe(1);
    expect(heldIndex(null, 0, [])).toBe(0);
  });
});
