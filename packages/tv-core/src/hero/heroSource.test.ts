import { describe, expect, it } from "vitest";

import type { HeroMode } from "@tentacle-tv/shared";
import {
  heroChoiceOf, heroItemsFrom, heroModeOf, heroRecoPicks, heroResumesFrom, heroSourceFor, heroStep, heroWaitMs, HERO_SOURCE_WAIT_MS,
  type HeroInputs, type HeroSource, type HeroStand,
} from "./heroSource";

const ALL: HeroInputs<string> = { resume: ["r1", "r2"], featured: ["f1", "f2", "f3", "f4", "f5", "f6"], fixed: "x", reco: ["c1", "c2"] };

describe("la source du héros, selon le mode gardé par le serveur", () => {
  it("suit le mode du compte, comme le web et le mobile", () => {
    expect(heroSourceFor("resume", ALL)).toBe("resume");
    expect(heroSourceFor("random", ALL)).toBe("featured");
    expect(heroSourceFor("fixed", ALL)).toBe("fixed");
    expect(heroSourceFor("reco", ALL)).toBe("reco");
    expect(heroItemsFrom("featured", ALL)).toEqual(["f1", "f2", "f3", "f4", "f5"]);
    expect(heroItemsFrom("fixed", ALL)).toEqual(["x"]);
  });

  it("cinq titres pour une mise en avant, toutes les reprises pour la bande", () => {
    const resume = Array.from({ length: 12 }, (_, i) => `r${i}`);
    expect(heroItemsFrom("resume", { ...ALL, resume })).toEqual(resume);
    expect(heroItemsFrom("reco", { ...ALL, reco: resume })).toHaveLength(5);
    expect(heroItemsFrom(null, ALL)).toEqual([]);
  });

  it("retombe sur la reprise, sinon la sélection, quand le mode n'a rien", () => {
    expect(heroSourceFor("reco", { ...ALL, reco: [] })).toBe("resume");
    expect(heroSourceFor("fixed", { ...ALL, fixed: null })).toBe("resume");
    expect(heroSourceFor("resume", { ...ALL, resume: [] })).toBe("featured");
  });

  it("Pour vous — Films / Séries : la source « reco », et le même repli silencieux", () => {
    for (const mode of ["recoMovies", "recoSeries"] as const) {
      expect(heroSourceFor(mode, ALL)).toBe("reco");
      expect(heroSourceFor(mode, { ...ALL, reco: [] })).toBe("resume");
      expect(heroSourceFor(mode, { ...ALL, reco: undefined })).toBeNull();
      expect(heroSourceFor(mode, { ...ALL, reco: undefined }, { waitedOut: true })).toBe("resume");
      expect(heroModeOf({ heroMode: mode }, false)).toBe(mode);
    }
  });

  it("une source inconnue (serveur plus récent) : la reprise, jamais un héros vide", () => {
    expect(heroModeOf({ heroMode: "recoAnime" }, false)).toBe("resume");
  });

  it("attend ce que le mode attend, au plus jusqu'à l'échéance", () => {
    expect(heroSourceFor(null, ALL)).toBeNull();
    expect(heroSourceFor("reco", { ...ALL, reco: undefined })).toBeNull();
    expect(heroSourceFor("reco", { ...ALL, reco: undefined }, { waitedOut: true })).toBe("resume");
    expect(heroSourceFor("fixed", { ...ALL, fixed: undefined })).toBeNull();
    expect(heroSourceFor("fixed", { ...ALL, fixed: undefined }, { waitedOut: true })).toBe("resume");
    // La reprise ne se devine pas : elle s'attend toujours.
    expect(heroSourceFor("resume", { ...ALL, resume: undefined }, { waitedOut: true })).toBeNull();
    expect(heroSourceFor("random", { ...ALL, featured: undefined })).toBeNull();
  });

  it("lit le mode du serveur, la reprise par défaut si la mise en page manque", () => {
    expect(heroModeOf({ heroMode: "reco" }, false)).toBe("reco");
    expect(heroModeOf(undefined, false)).toBeNull();
    expect(heroModeOf(undefined, true)).toBe("resume");
    expect(heroModeOf({ heroMode: "carrousel" }, false)).toBe("resume");
  });

  it("n'écarte jamais une reprise sans image : la bande est le seul endroit où la trouver", () => {
    const hasImage = (id: string) => id !== "nue";
    expect(heroResumesFrom(["a", "nue", "b"], hasImage)).toEqual(["a", "nue", "b"]);
    // Aucune n'a d'image : la scène prend une autre source, et la rangée « Reprendre » revient.
    expect(heroResumesFrom(["nue"], hasImage)).toEqual([]);
    expect(heroResumesFrom(undefined, hasImage)).toBeUndefined();
  });
});

/** Les titres propres à chaque mode, et comment le mode dit qu'il attend. */
const MODES: ReadonlyArray<{ mode: HeroMode; own: HeroSource; waiting: Partial<HeroInputs<string>> }> = [
  { mode: "reco", own: "reco", waiting: { reco: undefined } },
  { mode: "recoMovies", own: "reco", waiting: { reco: undefined } },
  { mode: "recoSeries", own: "reco", waiting: { reco: undefined } },
  { mode: "fixed", own: "fixed", waiting: { fixed: undefined } },
  { mode: "random", own: "featured", waiting: { featured: undefined } },
];

describe("un repli provisoire ne devient jamais définitif", () => {
  const choiceOf = (mode: HeroMode) => heroChoiceOf(mode, "x") as string;
  const step = (stand: HeroStand<string> | null, mode: HeroMode, inputs: HeroInputs<string>, waitedOut: boolean, watched: boolean) =>
    heroStep(stand, { mode, choice: choiceOf(mode), inputs, waitedOut, watched });
  const resumed = step(null, "resume", ALL, true, true);

  it.each(MODES)("$mode choisi dans les réglages, app ouverte depuis longtemps : ses titres, dès qu'ils sont là", ({ mode, own, waiting }) => {
    const slow = { ...ALL, ...waiting };
    // Hors de l'écran, l'attente du nouveau choix commence : les reprises restent.
    const pending = step(resumed, mode, slow, false, false);
    expect(pending?.source).toBe("resume");
    expect(step(pending, mode, ALL, false, false)?.source).toBe(own);
    // De retour à l'accueil avant la réponse : le choix est suivi, l'attente courant encore.
    expect(step(step(resumed, mode, slow, false, true), mode, ALL, false, true)?.source).toBe(own);
  });

  it.each(MODES)("$mode, réponse plus lente que l'attente : rien ne saute sous les yeux, le choix prend la main dès qu'on quitte l'accueil", ({ mode, own, waiting }) => {
    const slow = { ...ALL, ...waiting };
    let stand = step(resumed, mode, slow, true, true);
    expect(stand?.source).toBe("resume");
    stand = step(stand, mode, ALL, true, true);
    expect(stand?.source).toBe("resume");
    stand = step(stand, mode, ALL, true, false);
    expect(stand?.source).toBe(own);
    expect(step(stand, mode, ALL, true, true)?.source).toBe(own);
  });

  it("au démarrage à froid, « Pour vous » en retard : la reprise, puis « Pour vous » au retour sur l'accueil", () => {
    const slow = { ...ALL, reco: undefined };
    expect(step(null, "reco", slow, false, true)).toBeNull();
    let stand = step(null, "reco", slow, true, true);
    expect(stand?.source).toBe("resume");
    stand = step(stand, "reco", ALL, true, true);
    expect(stand).toMatchObject({ source: "resume", items: ["r1", "r2"] });
    expect(step(stand, "reco", ALL, true, false)).toMatchObject({ source: "reco", items: ["c1", "c2"] });
  });

  it("une page de recommandations encore en préparation (vide) : le repli, puis ses titres", () => {
    const empty = step(null, "reco", { ...ALL, reco: [] }, false, true);
    expect(empty?.source).toBe("resume");
    expect(step(empty, "reco", ALL, true, true)?.source).toBe("resume");
    expect(step(empty, "reco", ALL, true, false)?.source).toBe("reco");
  });

  it("rien à reprendre au départ, un film commencé depuis : la bande des reprises au retour du lecteur", () => {
    const featured = step(null, "resume", { ...ALL, resume: [] }, true, true);
    expect(featured?.source).toBe("featured");
    expect(step(featured, "resume", ALL, true, true)?.source).toBe("featured");
    expect(step(featured, "resume", ALL, true, false)?.source).toBe("resume");
  });

  it("la source montrée suit ses propres changements, et cède la place une fois vidée", () => {
    expect(step(resumed, "resume", { ...ALL, resume: ["r2"] }, true, true)?.items).toEqual(["r2"]);
    expect(step(resumed, "resume", { ...ALL, resume: [] }, true, true)?.source).toBe("featured");
  });

  it("un autre titre fixe : l'ancien reste le temps que le nouveau se lise, jamais les reprises entre les deux", () => {
    const first = heroStep(null, { mode: "fixed", choice: "fixed:x", inputs: ALL, waitedOut: true, watched: false });
    const pending = heroStep(first, { mode: "fixed", choice: "fixed:y", inputs: { ...ALL, fixed: undefined }, waitedOut: false, watched: false });
    expect(pending).toMatchObject({ source: "fixed", items: ["x"] });
    expect(heroStep(pending, { mode: "fixed", choice: "fixed:y", inputs: { ...ALL, fixed: "y" }, waitedOut: false, watched: true })?.items).toEqual(["y"]);
  });

  it("le mode n'est plus lu (un autre profil) : rien de l'ancien ne reste", () => {
    expect(heroStep(resumed, { mode: null, choice: null, inputs: ALL, waitedOut: true, watched: true })).toBeNull();
  });

  it("chaque choix a son attente ; le premier compte depuis l'ouverture", () => {
    expect(heroWaitMs(true, 900)).toBe(HERO_SOURCE_WAIT_MS - 900);
    expect(heroWaitMs(true, 9_000)).toBe(0);
    expect(heroWaitMs(false, 9_000)).toBe(HERO_SOURCE_WAIT_MS);
  });
});

describe("« Pour vous » sans aucun titre de la bibliothèque", () => {
  const rows = (own: string[]) => [
    { key: "forYou", items: own },
    { key: "forYouMovies", items: ["lib:m"] },
    { key: "inLibrary", items: ["lib:a", "lib:b"] },
  ];
  const pick = (served: readonly { key: string; items: string[] }[]) =>
    (served.find((row) => row.key === "forYou")?.items ?? []).filter((id) => id.startsWith("lib:"));

  it("la rangée « Dans votre bibliothèque » prend sa place, comme dans le moteur", () => {
    expect(heroRecoPicks(rows(["tmdb:1", "tmdb:2"]), pick)).toEqual(["lib:a", "lib:b"]);
  });

  it("un seul titre à soi suffit : la rangée de secours ne s'y mêle pas", () => {
    expect(heroRecoPicks(rows(["tmdb:1", "lib:z"]), pick)).toEqual(["lib:z"]);
  });

  it("ni l'une ni l'autre : rien, la reprise prendra le relais", () => {
    expect(heroRecoPicks([{ key: "forYou", items: ["tmdb:1"] }], pick)).toEqual([]);
    expect(heroRecoPicks(undefined, pick)).toEqual([]);
  });
});
