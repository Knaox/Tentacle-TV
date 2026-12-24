import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { TasteIndex } from "../scoring/tasteIndex";
import { anchorEvidence, contrastShare } from "../scoring/anchorEvidence";
import { rankKnownTitles } from "../candidates/knowledgeSource";
import { KinshipIndex, resetKinshipCache } from "./kinship";
import { accountRegister, registerGap } from "./register";
import { describedProfile, inferredProfile, resetProfileCache } from "./tasteVector";
import { parseKnowledge, setKnowledgeForTests } from "./titleKnowledge";

/** Un petit catalogue inventé : une énigme exigeante, sa parente, une comédie, un dessin animé, un bruyant. */
const CATALOGUE = parseKnowledge([
  "1|3|1|a|mystery-box,time-travel,cerebral,dark|2,4",
  "2|3|1|a|mystery-box,cerebral,tense,identity|1",
  "3|2|2|a|friends-sitcom,funny,cozy|",
  "4|3|0|a|mystery-box,time-loop,dark,small-town|1",
  "5|2|2|k|kids-adventure,funny,animals|",
  "6|0|2|t|robots,spectacular,nonsense,mystery-box|",
  "7|3|1|a|cerebral,mystery-box,time-travel,dark|",
].join("\n"), "movie");

const title = (id: number) => ({ key: `movie:${id}`, facetKeys: [], rating: null });

const use = (knowledge: typeof CATALOGUE | null) => {
  setKnowledgeForTests(knowledge);
  resetKinshipCache();
  resetProfileCache();
};
beforeEach(() => use(CATALOGUE));
afterEach(() => use(null));

describe("parenté de deux titres décrits", () => {
  const index = new KinshipIndex();
  const kinOf = (id: number) => {
    const fresh = new KinshipIndex();
    fresh.add(title(1));
    return fresh.similarities(title(id)).get(0) ?? 0;
  };

  it("un parent cité l'emporte sur la même promesse, qui l'emporte sur le genre voisin", () => {
    expect(kinOf(2)).toBeGreaterThan(kinOf(7));
    expect(kinOf(7)).toBeGreaterThan(kinOf(6));
    expect(kinOf(3)).toBe(0);
  });

  it("à promesse proche, l'exigence et le public éloignent", () => {
    const profile = (id: number) => describedProfile(`movie:${id}`)!;
    index.add(title(1));
    expect(profile(6).level).toBe(0);
    // Même étiquette « énigme », mais trois points d'exigence d'écart : presque rien.
    expect(kinOf(6)).toBeLessThan(0.15);
  });

  it("un titre que le savoir ne décrit pas garde un profil déduit, moins sûr", () => {
    const inferred = inferredProfile(["genre:18"], 7.8);
    expect(inferred.trust).toBe(0);
    expect(inferred.level).toBeGreaterThan(2);
    expect(inferred.audience).toBeNull();
  });
});

describe("le refus par contraste", () => {
  it("à parenté égale il compte à moitié ; plus du tout si l'aimé est nettement plus proche", () => {
    expect(contrastShare(0.5, 0.5)).toBe(0.5);
    expect(contrastShare(0.3, 0.6)).toBe(0);
    expect(contrastShare(0.7, 0.3)).toBe(1);
  });

  it("n'éloigne pas ce qui ressemble davantage à ce que le compte aime", () => {
    const anchor = (key: string, weight: number) => ({ key, title: key, weight, mediaType: "movie" as const });
    const anchors = [anchor("a", 1), anchor("b", -0.6)];
    const near = anchorEvidence(anchors, new Map([[0, 0.8], [1, 0.4]]), "c", {}, { neighbors: 5, sharpness: 1.5 });
    const far = anchorEvidence(anchors, new Map([[0, 0.2], [1, 0.6]]), "c", {}, { neighbors: 5, sharpness: 1.5 });
    expect(near.negative).toBe(0);
    expect(far.negative).toBeGreaterThan(0);
  });
});

describe("le registre d'un compte", () => {
  const loved = [1, 2, 4, 7].map((id) => ({ profile: { ...inferredProfile([], null), level: id % 4, trust: 1 }, weight: 1 }));

  it("écarte le creux et l'autre public, garde ce qui lui ressemble", () => {
    const register = accountRegister([1, 2, 4, 7].map((id) => ({ profile: describedProfile(`movie:${id}`)!, weight: 1 })));
    expect(registerGap(register, describedProfile("movie:2")!)).toBe(0);
    expect(registerGap(register, describedProfile("movie:6")!)).toBeGreaterThan(0.6);
    expect(registerGap(register, describedProfile("movie:5")!)).toBeGreaterThan(0.4);
  });

  it("n'existe pas sous quatre titres décrits : un profil maigre n'est pas jugé", () => {
    expect(accountRegister(loved.slice(0, 3))).toBeNull();
    expect(registerGap(null, describedProfile("movie:6")!)).toBe(0);
  });
});

describe("la source « parentés »", () => {
  it("parcourt le catalogue décrit et rend les plus proches, sans ce que la bibliothèque tient déjà", () => {
    const index = new TasteIndex(() => 1);
    index.add({ key: "movie:1", title: "Un", weight: 1, mediaType: "movie", liked: true }, [{ key: "genre:18", mult: 1 }]);
    const ranked = rankKnownTitles(index, (key) => key === "movie:4");
    expect(ranked[0].key).toBe("movie:2");
    expect(ranked.map((r) => r.key)).not.toContain("movie:4");
    expect(ranked.map((r) => r.key)).not.toContain("movie:1");
    expect(ranked.map((r) => r.key)).not.toContain("movie:3");
  });
});
