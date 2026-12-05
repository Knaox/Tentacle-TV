/**
 * Les règles pures d'Enrichir : des places réparties puis stables, une ancre partie remplacée sans nouveau tirage,
 * un titre entré dans la playlist qui quitte les suggestions, le seuil d'écoutes, les graines d'un tirage.
 */

import { describe, expect, it } from "vitest";
import type { MusicTrack } from "../../contract/musicTypes";
import { enrichSeeds, isKept, pickAnchors, reanchor, rememberRecent, withoutPresent, type StoredSuggestion } from "./enrichRules";

const keys = (n: number) => Array.from({ length: n }, (_, i) => `jf:${i}`);

function stored(id: string, after: string | null, key = `ext:x:${id}`): StoredSuggestion {
  return { id, key, identity: `titre ${id}|artiste`, track: { key } as MusicTrack, after, plays: 0, kept: false };
}

describe("places des suggestions", () => {
  it("une place par tranche de la playlist : réparties sur toute sa longueur", () => {
    const entries = keys(100);
    for (let run = 0; run < 30; run++) {
      const anchors = pickAnchors(entries, 10);
      expect(anchors).toHaveLength(10);
      anchors.forEach((anchor, slot) => {
        const index = Number(anchor.slice(3));
        expect(index).toBeGreaterThanOrEqual(slot * 10);
        expect(index).toBeLessThan((slot + 1) * 10);
      });
    }
  });

  it("le hasard décide de la place dans la tranche", () => {
    const entries = keys(100);
    const seen = new Set(Array.from({ length: 40 }, () => pickAnchors(entries, 5).join(",")));
    expect(seen.size).toBeGreaterThan(20);
  });

  it("plus de suggestions que de titres : chaque ancre reste un titre de la playlist", () => {
    const anchors = pickAnchors(keys(2), 3);
    expect(anchors).toHaveLength(3);
    for (const anchor of anchors) expect(["jf:0", "jf:1"]).toContain(anchor);
  });

  it("une playlist vide : aucune place", () => {
    expect(pickAnchors([], 3)).toEqual([]);
    expect(pickAnchors(keys(5), 0)).toEqual([]);
  });
});

describe("la playlist change", () => {
  it("une ancre encore présente ne bouge pas", () => {
    const list = [stored("a", "jf:1"), stored("b", "jf:3")];
    const out = reanchor(list, keys(5));
    expect(out.changed).toBe(false);
    expect(out.suggestions).toEqual(list);
  });

  it("une ancre partie est remplacée par un titre présent, le MÊME à chaque lecture", () => {
    const list = [stored("a", "jf:99"), stored("b", "jf:2")];
    const first = reanchor(list, keys(5));
    const second = reanchor(list, keys(5));
    expect(first.changed).toBe(true);
    expect(keys(5)).toContain(first.suggestions[0]?.after);
    expect(second.suggestions).toEqual(first.suggestions);
    expect(first.suggestions[1]?.after).toBe("jf:2");
  });

  it("une playlist vidée : les suggestions montent tout en haut", () => {
    expect(reanchor([stored("a", "jf:1")], []).suggestions[0]?.after).toBeNull();
  });

  it("un titre entré dans la playlist, ou refusé, quitte les suggestions", () => {
    const list = [stored("a", "jf:1", "jf:7"), stored("b", "jf:1"), stored("c", "jf:1")];
    const out = withoutPresent(list, { keys: new Set(["jf:7"]), identities: new Set(["titre c|artiste"]) });
    expect(out.map((s) => s.id)).toEqual(["b"]);
  });
});

describe("seuil d'écoutes complètes", () => {
  it("gardée à partir du seuil, jamais sans seuil, et pour de bon une fois gardée", () => {
    expect(isKept({ kept: false }, 4, 5)).toBe(false);
    expect(isKept({ kept: false }, 5, 5)).toBe(true);
    expect(isKept({ kept: false }, 50, null)).toBe(false);
    expect(isKept({ kept: true }, 0, null)).toBe(true);
  });
});

describe("graines d'un tirage", () => {
  it("une petite playlist : tous ses titres, les plus écoutés en dernier", () => {
    expect(enrichSeeds([{ key: "a", plays: 3 }, { key: "b", plays: 0 }, { key: "c", plays: 9 }], 50)).toEqual(["b", "a", "c"]);
  });

  it("une grande playlist : la moitié des graines sont ses titres les plus écoutés, en dernier", () => {
    const entries = Array.from({ length: 400 }, (_, i) => ({ key: `k${i}`, plays: i }));
    const seeds = enrichSeeds(entries, 50);
    expect(seeds).toHaveLength(50);
    expect(new Set(seeds).size).toBe(50);
    expect(seeds[49]).toBe("k399");
    expect(seeds.slice(25).map((k) => Number(k.slice(1))).every((n) => n >= 375)).toBe(true);
  });

  it("un titre présent deux fois ne compte qu'une graine", () => {
    expect(enrichSeeds([{ key: "a", plays: 1 }, { key: "a", plays: 1 }], 50)).toEqual(["a"]);
  });

  it("les tirages d'avant sont retenus, bornés", () => {
    expect(rememberRecent(["a"], ["b", "a"])).toEqual(["a", "b"]);
    expect(rememberRecent(Array.from({ length: 250 }, (_, i) => `k${i}`), [], 200)).toHaveLength(200);
  });
});
