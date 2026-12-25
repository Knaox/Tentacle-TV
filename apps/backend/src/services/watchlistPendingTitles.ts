import type { PendingTitle, PendingTitles } from "../watchlist/pendingTitles";
import { getPrisma } from "./db";
import { enqueueCrawl } from "./reco/metaCrawler";
import { filterByRights } from "./reco/recoRights";
import { libraryRightsFor } from "./search/libraryRights";
import { tmdbGenreName, type SwipeLang } from "./swipe/tmdbGenres";
import { getCachedMetaMany, getTitleMeta, metaKey, type TitleMeta } from "./tmdb/metaCache";
import { titleIn } from "./tmdb/titleTranslations";
import { type PendingFlag } from "./watchlistPending";

/** Fiches TMDB apprises pendant la requête ; le reste part au crawler et sera là à la lecture suivante. */
const FETCH_BUDGET = 12;
/** Le plus long que la requête attende ces fiches. */
const FETCH_WAIT_MS = 2_500;

export interface PendingRef {
  mediaType: "movie" | "tv";
  tmdbId: number;
  addedAt: number;
}

const refOf = (row: { mediaType: string; tmdbId: number; createdAt: Date }): PendingRef => ({
  mediaType: row.mediaType === "movie" ? "movie" : "tv",
  tmdbId: row.tmdbId,
  addedAt: row.createdAt.getTime(),
});

/** Pur : du dernier gardé au plus ancien, un titre une seule fois. */
export function newestFirst(refs: readonly PendingRef[]): PendingRef[] {
  const kept = new Map<string, PendingRef>();
  for (const ref of [...refs].sort((a, b) => b.addedAt - a.addedAt)) {
    const key = metaKey(ref.mediaType, ref.tmdbId);
    if (!kept.has(key)) kept.set(key, ref);
  }
  return [...kept.values()];
}

/** Ce que le compte a gardé de titres absents : le drapeau, et pour « J'aime » les likes du catalogue. */
async function pendingRefs(userId: string, flag: PendingFlag): Promise<PendingRef[]> {
  const prisma = getPrisma();
  const select = { mediaType: true, tmdbId: true, createdAt: true } as const;
  const [rows, likes] = await Promise.all([
    prisma.watchlistPending.findMany({ where: { jellyfinUserId: userId, flag }, select }),
    flag === "favorite" ? prisma.userLike.findMany({ where: { jellyfinUserId: userId }, select }) : [],
  ]);
  return newestFirst([...rows, ...likes].map(refOf));
}

/** Les fiches : le cache, périmé compris (une affiche ne change pas) ; puis quelques-unes à TMDB, sans faire attendre. */
async function metasOf(refs: readonly PendingRef[], userId: string): Promise<Map<string, TitleMeta>> {
  const metas = await getCachedMetaMany([...refs], { includeExpired: true });
  const missing = refs.filter((ref) => !metas.has(metaKey(ref.mediaType, ref.tmdbId)));
  if (missing.length === 0) return metas;
  const learn = Promise.all(
    missing.slice(0, FETCH_BUDGET).map(async (ref) => {
      const meta = await getTitleMeta(ref.mediaType, ref.tmdbId);
      if (meta) metas.set(metaKey(ref.mediaType, ref.tmdbId), meta);
    })
  );
  let timer: NodeJS.Timeout | undefined;
  await Promise.race([learn, new Promise((done) => (timer = setTimeout(done, FETCH_WAIT_MS)))]);
  clearTimeout(timer);
  enqueueCrawl(missing.slice(FETCH_BUDGET).map(({ mediaType, tmdbId }) => ({ mediaType, tmdbId })), `list:${userId}`);
  return metas;
}

/** Pur : un titre gardé et sa fiche, tels que sa carte les montre. */
export function describePending(ref: PendingRef, meta: TitleMeta | undefined, lang: SwipeLang): PendingTitle {
  const local = lang === "fr" ? titleIn(meta?.localTitles, "fr-FR") : null;
  return {
    key: metaKey(ref.mediaType, ref.tmdbId),
    mediaType: ref.mediaType,
    tmdbId: ref.tmdbId,
    title: local ?? (meta?.title || null),
    year: meta?.year ?? null,
    posterPath: meta?.posterPath ?? null,
    backdropPath: meta?.backdropPath ?? null,
    voteAverage: meta?.voteAverage || null,
    genres: (meta?.genres ?? []).flatMap((genre) => tmdbGenreName(genre.id, lang) ?? []),
    runtimeMinutes: ref.mediaType === "movie" ? meta?.runtimeMinutes || null : null,
    addedAt: ref.addedAt,
  };
}

/**
 * Les titres à la demande de Ma liste (`watchlist`) ou de Mes favoris (`favorite`), ceux que les droits du compte
 * laissent voir. Un titre sans fiche y est quand même, sans nom : le client dit ce qu'il en sait. `null` : le serveur
 * ne peut pas encore juger de ses droits — la route le dit (503), jamais une liste faussement vide.
 */
export async function pendingTitles(userId: string, flag: PendingFlag, lang: SwipeLang): Promise<PendingTitles | null> {
  const kept = await pendingRefs(userId, flag);
  if (kept.length === 0) return { titles: [] };
  // Droits pas encore lisibles (le serveur démarre, Jellyfin muet) : on ne dit pas que la liste est vide.
  if ((await libraryRightsFor(userId)) === null) return null;
  const refs = await filterByRights(userId, kept);
  const metas = await metasOf(refs, userId);
  return { titles: refs.map((ref) => describePending(ref, metas.get(metaKey(ref.mediaType, ref.tmdbId)), lang)) };
}
