/**
 * Les règles pures des suggestions : l'identité d'un titre, le tirage (exclusions, poids, plafond par artiste,
 * jamais deux fois le même titre), le rangement et le mélange bibliothèque / extension.
 */

import { describe, expect, it } from "vitest";
import { artistCap, drawCandidates, mergeCandidates, mixSources, seedRecency, spread, trackIdentity, type Candidate, type Exclusions } from "./suggestRules";

const NONE: Exclusions = { keys: new Set(), identities: new Set() };

function candidate(key: string, artist: string | null, weight = 1, title = key, album: string | null = null): Candidate<string> {
  return { item: key, key, identity: trackIdentity(title, artist), artist, album, weight };
}

/** Un aléa déterminé (mulberry32) : les tirages se rejouent. */
function seeded(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

describe("identité d'un titre", () => {
  it("une autre parution du même titre a la même identité", () => {
    const base = trackIdentity("Heroes", "David Bowie");
    expect(trackIdentity("Heroes (2017 Remaster)", "David Bowie")).toBe(base);
    expect(trackIdentity("Heroes [Live]", "david bowie")).toBe(base);
    expect(trackIdentity("Heroes - Single Version", "David Bowie")).toBe(base);
    expect(trackIdentity("“Heroes”", "David  Bowie")).toBe(base);
  });

  it("les accents et la casse ne comptent pas, l'artiste si", () => {
    expect(trackIdentity("Été Indien", "Joe Dassin")).toBe(trackIdentity("ete indien", "JOE DASSIN"));
    expect(trackIdentity("Hallelujah", "Jeff Buckley")).not.toBe(trackIdentity("Hallelujah", "Leonard Cohen"));
  });

  it("un titre qui n'est que des parenthèses garde son nom", () => {
    expect(trackIdentity("(Interlude)", "X")).toBe("interlude|x");
  });
});

describe("tirage", () => {
  it("jamais un titre exclu, par clé ou par identité", () => {
    const pool = [candidate("a", "A"), candidate("b", "B"), candidate("c", "C", 1, "Titre (Live)"), candidate("d", "D")];
    const exclusions: Exclusions = { keys: new Set(["a"]), identities: new Set([trackIdentity("Titre", "C")]) };
    for (let seed = 1; seed <= 50; seed++) {
      const keys = drawCandidates(pool, 4, exclusions, seeded(seed)).map((c) => c.key);
      expect(keys.sort()).toEqual(["b", "d"]);
    }
  });

  it("jamais deux fois la même identité dans un lot (deux parutions du même titre)", () => {
    const pool = [candidate("a1", "A", 5, "Chanson"), candidate("a2", "A", 5, "Chanson (Remastered)"), candidate("b", "B"), candidate("c", "C")];
    for (let seed = 1; seed <= 50; seed++) {
      const picked = drawCandidates(pool, 4, NONE, seeded(seed));
      expect(new Set(picked.map((c) => c.identity)).size).toBe(picked.length);
      expect(picked).toHaveLength(3);
    }
  });

  it("au plus deux titres du même artiste sur cinq, tant qu'il y a d'autres artistes", () => {
    expect(artistCap(5)).toBe(2);
    const pool = [...Array.from({ length: 30 }, (_, i) => candidate(`a${i}`, "A", 5)), ...Array.from({ length: 6 }, (_, i) => candidate(`o${i}`, `O${i}`, 0.2))];
    for (let seed = 1; seed <= 50; seed++) {
      const picked = drawCandidates(pool, 5, NONE, seeded(seed));
      expect(picked).toHaveLength(5);
      expect(picked.filter((c) => c.artist === "A").length).toBeLessThanOrEqual(2);
    }
  });

  it("une bibliothèque d'un seul artiste : ses titres plutôt que le silence", () => {
    const pool = Array.from({ length: 10 }, (_, i) => candidate(`a${i}`, "A"));
    expect(drawCandidates(pool, 5, NONE, seeded(7))).toHaveLength(5);
  });

  it("un candidat lourd sort bien plus souvent qu'un candidat léger", () => {
    const pool = [candidate("lourd", "A", 3), ...Array.from({ length: 9 }, (_, i) => candidate(`leger${i}`, `L${i}`, 0.15))];
    let heavy = 0;
    const random = seeded(42);
    for (let i = 0; i < 400; i++) if (drawCandidates(pool, 1, NONE, random)[0]?.key === "lourd") heavy++;
    // Poids 3 contre 9 × 0,15 : attendu ≈ 69 % ; un tirage uniforme donnerait 10 %.
    expect(heavy).toBeGreaterThan(220);
    expect(heavy).toBeLessThan(340);
  });

  it("deux tirages ne rendent pas la même suite (le hasard, pas un classement)", () => {
    const pool = Array.from({ length: 40 }, (_, i) => candidate(`t${i}`, `A${i}`));
    const first = drawCandidates(pool, 5, NONE, seeded(1)).map((c) => c.key);
    const second = drawCandidates(pool, 5, NONE, seeded(2)).map((c) => c.key);
    expect(first).not.toEqual(second);
  });

  it("rien à tirer : une liste vide", () => {
    expect(drawCandidates([], 5, NONE)).toEqual([]);
    expect(drawCandidates([candidate("a", "A")], 0, NONE)).toEqual([]);
  });
});

describe("rangement et mélange", () => {
  it("deux titres du même artiste ne se suivent pas quand un autre ordre existe", () => {
    const out = spread([candidate("a1", "A"), candidate("a2", "A"), candidate("b", "B"), candidate("c", "C")]);
    for (let i = 1; i < out.length; i++) expect(out[i]?.artist).not.toBe(out[i - 1]?.artist);
  });

  it("les raisons s'ajoutent, un candidat n'est gardé qu'une fois", () => {
    const merged = mergeCandidates([[candidate("a", "A", 3)], [candidate("a", "A", 1.5), candidate("b", "B", 1)]]);
    expect(merged.map((c) => [c.key, c.weight])).toEqual([["a", 4.5], ["b", 1]]);
  });

  it("deux titres d'extension sur cinq, répartis dans le lot", () => {
    const lot = mixSources(["l1", "l2", "l3", "l4", "l5"], ["e1", "e2", "e3"], 5);
    expect(lot).toHaveLength(5);
    expect(lot.filter((t) => t.startsWith("e"))).toEqual(["e1", "e2"]);
    expect(lot[0]).toBe("l1");
    expect(lot.slice(-2).every((t) => t.startsWith("e"))).toBe(false);
  });

  it("une bibliothèque qui n'a pas de quoi finir le lot : l'extension comble", () => {
    expect(mixSources(["l1"], ["e1", "e2", "e3", "e4", "e5"], 5).sort()).toEqual(["e1", "e2", "e3", "e4", "l1"]);
    expect(mixSources([], ["e1", "e2"], 5)).toEqual(["e1", "e2"]);
  });

  it("sans titre d'extension : la bibliothèque seule", () => {
    expect(mixSources(["l1", "l2", "l3", "l4", "l5", "l6"], [], 5)).toEqual(["l1", "l2", "l3", "l4", "l5"]);
  });

  it("la graine la plus récente pèse le plus", () => {
    expect(seedRecency(0, 1)).toBe(1);
    expect(seedRecency(0, 5)).toBeCloseTo(0.4);
    expect(seedRecency(4, 5)).toBeCloseTo(1);
  });
});
