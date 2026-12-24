import { getPrisma } from "../db";
import { tmdbConfigured, tmdbFetch } from "./client";
import type { TmdbPriority } from "./client";
import { readCachedTitles } from "./cachedTitles";
import { slimRecommendations } from "./titleNeighbors";
import { normalize, slimCredits } from "./titlePayload";
import type { RawTmdbTitle, TitleMeta } from "./titlePayload";
import { slimTranslations } from "./titleTranslations";

// La fiche et ses types vivent dans titlePayload, les plateformes dans providerNormalize ;
// ré-exportés pour les importeurs historiques (rowBuilder, providerDirectory…).
export type { ProviderRef } from "./providerNormalize";
export type { NamedRef, TitleMeta } from "./titlePayload";

// Les métadonnées d'un titre ne changent quasiment jamais : 30 jours, avec un
// étalement pour que tout le cache n'expire pas la même nuit.
const TTL_MS = 30 * 24 * 3600_000;
const TTL_JITTER_MS = 3 * 24 * 3600_000;

/** Le payload brut en cache, ou null (absent, périmé, illisible). */
async function readCachedRaw(
  mediaType: "movie" | "tv",
  tmdbId: number
): Promise<RawTmdbTitle | null> {
  const prisma = getPrisma();
  const row = await prisma.tmdbMetaCache.findUnique({
    where: { mediaType_tmdbId: { mediaType, tmdbId } },
  });
  if (!row || row.expiresAt.getTime() < Date.now()) return null;
  try {
    return JSON.parse(row.payload) as RawTmdbTitle;
  } catch {
    return null;
  }
}

/** Lit le cache sans jamais appeler TMDB (null si absent ou périmé). */
export async function getCachedMeta(
  mediaType: "movie" | "tv",
  tmdbId: number
): Promise<TitleMeta | null> {
  const raw = await readCachedRaw(mediaType, tmdbId);
  return raw ? normalize(mediaType, raw) : null;
}

/** Clé des lectures groupées (« movie:603 ») — même forme que les clés du pool. */
export function metaKey(mediaType: "movie" | "tv", tmdbId: number): string {
  return `${mediaType}:${tmdbId}`;
}

/**
 * Lecture groupée du cache, jamais d'appel TMDB : UNE requête par tranche
 * d'identités, réduite aux champs utiles (cf. cachedTitles). Une ligne périmée ou illisible est
 * simplement absente de la carte rendue — comme pour getCachedMeta — sauf
 * `includeExpired` : les statistiques n'y lisent que des faits qui ne
 * bougent pas (genres, pays, casting), et le moteur rafraîchit à son rythme.
 */
export async function getCachedMetaMany(
  refs: Array<{ mediaType: "movie" | "tv"; tmdbId: number }>,
  opts: { includeExpired?: boolean } = {}
): Promise<Map<string, TitleMeta>> {
  const out = new Map<string, TitleMeta>();
  if (refs.length === 0) return out;
  const now = Date.now();
  // Dédup en amont : plusieurs signaux visent souvent le même titre.
  const wanted = new Map(refs.map((ref) => [metaKey(ref.mediaType, ref.tmdbId), ref]));
  for (const row of await readCachedTitles([...wanted.values()])) {
    if (!opts.includeExpired && row.expiresAt < now) continue;
    out.set(metaKey(row.mediaType, row.tmdbId), normalize(row.mediaType, row.raw));
  }
  return out;
}

/**
 * Métadonnées d'un titre : cache d'abord, sinon UN appel TMDB
 * (`append_to_response=keywords,credits,watch/providers,recommendations,translations`
 * — détails, mots-clés, casting, plateformes, voisins collaboratifs et titres
 * traduits en une seule requête). Rend null si TMDB n'est pas configuré ou en échec : le
 * moteur dégrade sur les facettes Jellyfin.
 *
 * Invalidation DOUCE : une ligne d'avant la clé watch/providers vaut un
 * défaut de cache — refetch sous les budgets existants, le cache de 30 jours
 * se met à niveau progressivement, top titres d'abord. Une ligne sans
 * `recommendations` reste servie telle quelle, sauf `upgrade` : le profil de
 * goût paie ce refetch pour ses titres forts (sous son budget).
 */
export async function getTitleMeta(
  mediaType: "movie" | "tv",
  tmdbId: number,
  opts: { priority?: TmdbPriority; upgrade?: boolean } = {}
): Promise<TitleMeta | null> {
  const cached = await readCachedRaw(mediaType, tmdbId);
  const upToDate = cached && "watch/providers" in cached && (!opts.upgrade || "recommendations" in cached);
  if (cached && upToDate) return normalize(mediaType, cached);
  if (!tmdbConfigured()) return cached ? normalize(mediaType, cached) : null;

  try {
    const raw = await tmdbFetch<RawTmdbTitle>(
      `/${mediaType}/${tmdbId}`,
      { append_to_response: "keywords,credits,watch/providers,recommendations,translations" },
      { priority: opts.priority }
    );
    raw.recommendations = slimRecommendations(raw.recommendations, mediaType);
    raw.credits = slimCredits(raw.credits);
    // Les titres traduits arrivent dans le même appel ; le reste (résumés) ne se garde pas.
    raw.localTitles = slimTranslations(raw.translations);
    delete raw.translations;
    const prisma = getPrisma();
    const expiresAt = new Date(Date.now() + TTL_MS + Math.random() * TTL_JITTER_MS);
    await prisma.tmdbMetaCache.upsert({
      where: { mediaType_tmdbId: { mediaType, tmdbId } },
      create: { mediaType, tmdbId, payload: JSON.stringify(raw), expiresAt },
      update: { payload: JSON.stringify(raw), fetchedAt: new Date(), expiresAt },
    });
    return normalize(mediaType, raw);
  } catch {
    return null;
  }
}

/** Parcourt tout le cache et rend les métadonnées normalisées (job IDF). */
export async function getAllCachedMeta(): Promise<TitleMeta[]> {
  const prisma = getPrisma();
  const out: TitleMeta[] = [];
  // Par pages : d'un bloc, 12 000 fiches brutes (~50 Ko chacune) dépassent la plus
  // longue chaîne que le moteur de Prisma sait rendre à Node — le recalcul de l'IDF
  // échouait (« Failed to convert rust String into napi string »).
  for (let skip = 0; ; skip += ALL_META_PAGE) {
    const rows = await prisma.tmdbMetaCache.findMany({
      select: { mediaType: true, tmdbId: true, payload: true },
      orderBy: [{ mediaType: "asc" }, { tmdbId: "asc" }],
      skip,
      take: ALL_META_PAGE,
    });
    for (const row of rows) {
      try {
        out.push(normalize(row.mediaType as "movie" | "tv", JSON.parse(row.payload) as RawTmdbTitle));
      } catch {
        // Ligne illisible : on l'ignore, le prochain fetch la réécrira.
      }
    }
    if (rows.length < ALL_META_PAGE) break;
  }
  return out;
}

const ALL_META_PAGE = 500;
