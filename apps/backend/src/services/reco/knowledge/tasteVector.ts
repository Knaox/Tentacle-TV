import type { Audience } from "./titleKnowledge";
import { knowledgeOf, tagIdfOf, tagsOfKeyword } from "./titleKnowledge";

/**
 * Le PROFIL D'UN TITRE pour la parenté : ses étiquettes pondérées (norme 1), son
 * exigence, son rythme, son public. Du savoir figé s'il est décrit ; sinon DÉDUIT de
 * ses mots-clés TMDB et de sa note — un titre sorti hier garde ainsi un profil,
 * moins sûr (`trust`).
 */
export interface TitleProfile {
  tags: ReadonlyMap<string, number>;
  level: number | null;
  pace: number | null;
  audience: Audience | null;
  /** 1 = décrit ; moins = déduit, à la mesure de ce que ses mots-clés disent. */
  trust: number;
}

/** La première étiquette pèse deux fois la huitième. */
const RANK_DECAY = 0.14;
/** Un profil déduit ne vaut jamais un profil écrit. */
const INFERRED_TRUST_MAX = 0.75;
/** Mots-clés parlants pour une confiance pleine d'un profil déduit. */
const INFERRED_FULL_KEYWORDS = 6;
const INFERRED_TAGS_MAX = 10;

function normalized(raw: ReadonlyMap<string, number>): Map<string, number> {
  let norm = 0;
  for (const v of raw.values()) norm += v * v;
  const inv = norm > 0 ? 1 / Math.sqrt(norm) : 0;
  return new Map([...raw].map(([k, v]) => [k, v * inv]));
}

/** L'exigence déduite de la note du public, resserrée : la note en dit peu. */
function levelOfRating(rating: number | null): number | null {
  if (rating == null || rating <= 0) return null;
  return Math.min(3.2, Math.max(0.6, (rating - 5) * 0.85));
}

/** Profils des titres décrits, calculés une fois : le savoir ne change pas en marche. */
const described = new Map<string, TitleProfile>();

/** Oublie ce qui a été calculé d'un autre savoir (tests). */
export function resetProfileCache(): void {
  described.clear();
}

export function describedProfile(key: string): TitleProfile | null {
  const k = knowledgeOf(key);
  if (!k || k.tags.length === 0) return null;
  const known = described.get(key);
  if (known) return known;
  const raw = new Map<string, number>();
  k.tags.forEach((tag, rank) => raw.set(tag, tagIdfOf(tag) / (1 + RANK_DECAY * rank)));
  const profile: TitleProfile = { tags: normalized(raw), level: k.level, pace: k.pace, audience: k.audience, trust: 1 };
  described.set(key, profile);
  return profile;
}

/** Pur (au savoir près) : le profil déduit des facettes d'un titre que le savoir ne décrit pas. */
export function inferredProfile(facetKeys: Iterable<string>, rating: number | null): TitleProfile {
  const raw = new Map<string, number>();
  let telling = 0;
  for (const key of facetKeys) {
    if (!key.startsWith("kw:")) continue;
    const tags = tagsOfKeyword(Number(key.slice(3)));
    if (tags.length) telling++;
    for (const { tag, weight } of tags) raw.set(tag, (raw.get(tag) ?? 0) + weight * tagIdfOf(tag));
  }
  const top = new Map([...raw].sort((a, b) => b[1] - a[1]).slice(0, INFERRED_TAGS_MAX));
  return {
    tags: normalized(top),
    level: levelOfRating(rating),
    pace: null,
    audience: null,
    trust: INFERRED_TRUST_MAX * Math.min(1, telling / INFERRED_FULL_KEYWORDS),
  };
}

export function profileOf(key: string, facetKeys: Iterable<string>, rating: number | null): TitleProfile {
  return describedProfile(key) ?? inferredProfile(facetKeys, rating);
}
