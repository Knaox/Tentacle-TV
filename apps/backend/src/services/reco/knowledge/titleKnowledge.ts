import { KEYWORD_TAGS } from "./data/keywords";
import { MOVIES } from "./data/movies";
import { SERIES } from "./data/series";

/**
 * Le SAVOIR FIGÉ du moteur : ce que les titres connus promettent (l'énigme, la bande
 * d'amis, la vengeance), leur ton, leur exigence, leur rythme, leur public, et leurs
 * parents — ce qu'on conseillerait à qui les a adorés. TMDB dit de quoi un titre
 * PARLE ; ceci dit pourquoi on l'aime. Écrit une fois, embarqué, lu en mémoire : aucun
 * appel, aucun historique qui sorte du serveur. Se refait par `scripts/reco-knowledge`.
 *
 * Une ligne : `157336|3|1|a|space,parent-child,…|movie parents,tv parents`.
 */

/** Enfants, famille, adolescents, adultes, adultes avertis. */
export type Audience = "k" | "f" | "t" | "a" | "x";

export interface TitleKnowledge {
  /** Exigence : 0 jetable, 2 grand public solide, 4 cinéma d'auteur. */
  level: number;
  /** 0 contemplatif, 1 posé, 2 vif. */
  pace: number;
  audience: Audience;
  /** Promesse du récit puis ton, de la plus importante à la moins importante. */
  tags: readonly string[];
  /** Clés des titres parents (« movie:27205 »), du plus sûr au moins sûr. */
  kin: readonly string[];
}

let titles: Map<string, TitleKnowledge> | null = null;
let citedBy: Map<string, Array<{ key: string; rank: number }>> | null = null;
let tagIdf: Map<string, number> | null = null;
let keywordTags: Map<number, Array<{ tag: string; weight: number }>> | null = null;

const kinKey = (ref: string): string => (ref.startsWith("t") ? `tv:${ref.slice(1)}` : `movie:${ref}`);

/** Pur : les lignes d'un fichier de savoir. */
export function parseKnowledge(text: string, mediaType: "movie" | "tv"): Map<string, TitleKnowledge> {
  const out = new Map<string, TitleKnowledge>();
  for (const line of text.split("\n")) {
    if (!line) continue;
    const [id, level, pace, audience, tags, kin = ""] = line.split("|");
    out.set(`${mediaType}:${id}`, {
      level: Number(level),
      pace: Number(pace),
      audience: audience as Audience,
      tags: tags ? tags.split(",") : [],
      kin: kin ? kin.split(",").map(kinKey) : [],
    });
  }
  return out;
}

function load(): Map<string, TitleKnowledge> {
  if (!titles) titles = new Map([...parseKnowledge(MOVIES, "movie"), ...parseKnowledge(SERIES, "tv")]);
  return titles;
}

export function knowledgeOf(key: string): TitleKnowledge | undefined {
  return load().get(key);
}

/** Tous les titres décrits (la source « parentés » les parcourt). */
export function allKnowledge(): ReadonlyMap<string, TitleKnowledge> {
  return load();
}

/** Les titres qui CITENT celui-ci parmi leurs parents, et à quel rang. */
export function citationsOf(key: string): ReadonlyArray<{ key: string; rank: number }> {
  if (!citedBy) {
    citedBy = new Map();
    for (const [from, k] of load()) {
      k.kin.forEach((to, rank) => {
        const list = citedBy!.get(to);
        if (list) list.push({ key: from, rank });
        else citedBy!.set(to, [{ key: from, rank }]);
      });
    }
  }
  return citedBy.get(key) ?? [];
}

/** Ce qu'une étiquette apprend : rare (« nordic-noir »), beaucoup ; partout (« tense »), peu. */
export function tagIdfOf(tag: string): number {
  if (!tagIdf) {
    const counts = new Map<string, number>();
    for (const k of load().values()) for (const t of k.tags) counts.set(t, (counts.get(t) ?? 0) + 1);
    const total = Math.max(1, load().size);
    tagIdf = new Map([...counts].map(([t, n]) => [t, Math.log(1 + total / (1 + n))]));
  }
  return tagIdf.get(tag) ?? 0;
}

/** Les étiquettes qu'annonce un mot-clé TMDB (appris des titres décrits) : pour un titre sans fiche de savoir. */
export function tagsOfKeyword(id: number): ReadonlyArray<{ tag: string; weight: number }> {
  if (!keywordTags) {
    keywordTags = new Map();
    for (const line of KEYWORD_TAGS.split("\n")) {
      if (!line) continue;
      const [kw, rest] = line.split("|");
      keywordTags.set(Number(kw), rest.split(",").map((pair) => {
        const [tag, weight] = pair.split(":");
        return { tag, weight: Number(weight) / 100 };
      }));
    }
  }
  return keywordTags.get(id) ?? [];
}

/** Remplace le savoir (tests) ; `null` rend celui du serveur. */
export function setKnowledgeForTests(next: Map<string, TitleKnowledge> | null): void {
  titles = next;
  citedBy = null;
  tagIdf = null;
}
