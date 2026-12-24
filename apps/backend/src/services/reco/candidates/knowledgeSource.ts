import { getCachedMetaMany, getTitleMeta } from "../../tmdb/metaCache";
import type { TitleMeta } from "../../tmdb/metaCache";
import { titleIn } from "../../tmdb/titleTranslations";
import { facetsFromTmdb } from "../facets";
import { allKnowledge } from "../knowledge/titleKnowledge";
import { anchorEvidence } from "../scoring/anchorEvidence";
import type { Candidate } from "../scoring/strategy";
import type { TasteIndex } from "../scoring/tasteIndex";
import { titleLanguage } from "../titleLanguage";
import { mapLimit } from "../../../utils/mapLimit";
import { isReleasedOn } from "./released";

/**
 * La source « parentés » : le catalogue DÉCRIT (services/reco/knowledge) parcouru en entier
 * pour CE compte. Les listes TMDB d'un titre aimé n'atteignent qu'un tiers de ce qu'un bon
 * conseiller proposerait ; ici, tout titre connu qui partage la promesse, le ton ou les
 * parents de ce que le compte aime devient candidat — en bibliothèque ou non.
 */

/** Titres gardés du parcours, les plus proches d'abord. */
export const KNOWLEDGE_CANDIDATES_MAX = 700;
/** Fiches TMDB absentes payées par génération ; le reste attend le crawler (cf. `wanted`). */
const KNOWLEDGE_FETCH_MAX = 40;
const FETCH_PARALLEL = 4;
const SCAN = { neighbors: 5, sharpness: 1.5 };

export interface KnownTitle {
  key: string;
  strength: number;
}

/** Pur (au savoir près) : les titres décrits, ou cités par un titre décrit, les plus proches des goûts. */
export function rankKnownTitles(index: TasteIndex, skip: (key: string) => boolean, max = KNOWLEDGE_CANDIDATES_MAX): KnownTitle[] {
  const keys = new Set<string>();
  for (const [key, k] of allKnowledge()) {
    keys.add(key);
    for (const kin of k.kin) keys.add(kin);
  }
  const out: KnownTitle[] = [];
  for (const key of keys) {
    if (skip(key)) continue;
    const evidence = anchorEvidence(index.anchors, index.knownKinship(key), key, {}, SCAN);
    const strength = evidence.positive - evidence.negative;
    if (strength > 0) out.push({ key, strength });
  }
  return out.sort((a, b) => b.strength - a.strength || (a.key < b.key ? -1 : 1)).slice(0, max);
}

function toKnownCandidate(meta: TitleMeta): Candidate {
  const local = titleIn(meta.localTitles, titleLanguage());
  return {
    key: `${meta.mediaType}:${meta.tmdbId}`,
    mediaType: meta.mediaType,
    tmdbId: meta.tmdbId,
    title: local ?? meta.title,
    year: meta.year,
    facets: facetsFromTmdb(meta),
    voteAverage: meta.voteAverage,
    voteCount: meta.voteCount,
    popularity: meta.popularity,
    source: "tmdb_rec",
    posterPath: meta.posterPath,
    backdropPath: meta.backdropPath,
    titleLocalized: local !== null,
  };
}

const refOf = (key: string): { mediaType: "movie" | "tv"; tmdbId: number } => {
  const [mediaType, id] = key.split(":");
  return { mediaType: mediaType as "movie" | "tv", tmdbId: Number(id) };
};

export interface KnownCandidates {
  candidates: Candidate[];
  /** Proches des goûts mais sans fiche : au crawler de les apprendre. */
  wanted: Array<{ mediaType: "movie" | "tv"; tmdbId: number }>;
}

/** Les candidats du catalogue décrit : fiches en cache, plus quelques-unes payées (jamais en passe rapide). */
export async function candidatesFromKnowledge(index: TasteIndex, opts: { quick: boolean; inLibrary: (key: string) => boolean }): Promise<KnownCandidates> {
  const ranked = rankKnownTitles(index, opts.inLibrary);
  const metas = await getCachedMetaMany(ranked.map((k) => refOf(k.key)), { includeExpired: true });
  const absent = ranked.filter((k) => !metas.has(k.key)).map((k) => refOf(k.key));
  const paid = opts.quick ? [] : absent.slice(0, KNOWLEDGE_FETCH_MAX);
  await mapLimit(paid, FETCH_PARALLEL, async (ref) => {
    const meta = await getTitleMeta(ref.mediaType, ref.tmdbId, { priority: "background" });
    if (meta) metas.set(`${ref.mediaType}:${ref.tmdbId}`, meta);
  });
  const candidates = ranked
    .map((k) => metas.get(k.key))
    .filter((m): m is TitleMeta => !!m && isReleasedOn(m.releaseDate))
    .map(toKnownCandidate);
  return { candidates, wanted: absent.slice(paid.length) };
}
