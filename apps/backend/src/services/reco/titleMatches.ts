import { getCachedMetaMany, getTitleMeta, metaKey } from "../tmdb/metaCache";
import type { TitleMeta } from "../tmdb/metaCache";
import type { LibraryEntry, LibraryIndex } from "./candidates/libraryIndex";
import { getLibraryIndexMemo } from "./candidates/libraryMemo";
import { formatAversion } from "./aversion";
import type { UniverseAversion } from "./aversion";
import { facetsFromJellyfin, facetsFromTmdb, mergeUniverseFacets } from "./facets";
import { poolStatus, readPool } from "./generationJob";
import type { PoolEntry, PoolPayload } from "./generationJob";
import { idfLoadedAt, loadIdfFromDb } from "./idfStore";
import { enqueueCrawl } from "./metaCrawler";
import { harvestLabels } from "./poolEnrichment";
import { matchAgainst } from "./poolMatch";
import { applyNeighborSupport, preparePoolTaste } from "./poolTaste";
import type { RecoTitleMatch, RecoTitles, RecoWhy } from "./recoPageTypes";
import { rightsFilterFor } from "./recoRights";
import { whyOf } from "./recoWhy";
import type { Candidate, TasteVector } from "./scoring/strategy";
import { TasteScoringStrategy } from "./scoring/tasteStrategy";
import { serveContext } from "./serveContext";
import { themeAversion } from "./themeAversion";
import { getPrisma } from "../db";
import type { TitleRef } from "./titleRefs";

/**
 * NOTER UNE LISTE DONNÉE (Ma liste) pour un compte, sur l'échelle de la page. Ma liste est justement écartée
 * du pool : chaque titre est donc noté par la stratégie du compte, étalonnée comme l'a été son pool, puis prend
 * la place qu'il y aurait — la correspondance est celle de ce rang (`matchAgainst`). Aucune écriture : ni pool,
 * ni instantané, ni mémoire de l'affiché.
 */

/** Fiches TMDB apprises pendant la requête ; le reste part au crawler et se note la fois d'après. */
const FETCH_BUDGET = 12;
/** Le plus long que la requête attende ces fiches. */
const FETCH_WAIT_MS = 2_500;
/** Titres notés d'une traite : entre deux paquets, le serveur sert les autres. */
const BATCH = 40;
/** Comptes dont les notes restent en mémoire, tant que leur pool n'a pas changé. */
const MEMO_ACCOUNTS = 40;

interface Told {
  match: number;
  why: RecoWhy[];
}

/** Les notes déjà calculées d'un compte, pour UN pool. */
const memo = new Map<string, { stamp: string; told: Map<string, Told> }>();

function toldOf(userId: string, stamp: string): Map<string, Told> {
  const known = memo.get(userId);
  memo.delete(userId);
  const kept = known?.stamp === stamp ? known : { stamp, told: new Map<string, Told>() };
  memo.set(userId, kept);
  if (memo.size > MEMO_ACCOUNTS) memo.delete(memo.keys().next().value!);
  return kept.told;
}

/** Le titre de chaque référence, dans la bibliothèque du compte ou chez TMDB ; null : inconnu d'ici. */
export interface Wanted {
  ref: string;
  key: string;
  mediaType: "movie" | "tv";
  tmdbId: number;
  entry: LibraryEntry | undefined;
}

function resolve(refs: readonly TitleRef[], library: LibraryIndex): Wanted[] {
  const byItem = new Map(library.entries.map((entry) => [entry.itemId.replace(/-/g, "").toLowerCase(), entry]));
  const out: Wanted[] = [];
  for (const wanted of refs) {
    const entry = "itemId" in wanted ? byItem.get(wanted.itemId) : library.byKey.get(metaKey(wanted.mediaType, wanted.tmdbId));
    const title = entry ?? ("itemId" in wanted ? null : wanted);
    // Hors de la bibliothèque du compte, ou sans identité TMDB : rien à noter, rien à dire.
    if (title) out.push({ ref: wanted.ref, key: metaKey(title.mediaType, title.tmdbId), mediaType: title.mediaType, tmdbId: title.tmdbId, entry });
  }
  return out;
}

/** Les fiches : le cache, périmé compris ; puis quelques-unes à TMDB, pour ce que le cache ignore. */
async function metasOf(wanted: readonly Wanted[], userId: string): Promise<Map<string, TitleMeta>> {
  const metas = await getCachedMetaMany([...wanted], { includeExpired: true });
  const missing = wanted.filter((w) => !metas.has(w.key));
  // Un titre hors bibliothèque n'a rien d'autre que sa fiche : il passe avant.
  missing.sort((a, b) => Number(!!a.entry) - Number(!!b.entry));
  const learn = Promise.all(
    missing.slice(0, FETCH_BUDGET).map(async (w) => {
      const meta = await getTitleMeta(w.mediaType, w.tmdbId);
      if (meta) metas.set(w.key, meta);
    })
  );
  let timer: NodeJS.Timeout | undefined;
  await Promise.race([learn, new Promise((done) => (timer = setTimeout(done, FETCH_WAIT_MS)))]);
  clearTimeout(timer);
  enqueueCrawl(
    missing.slice(FETCH_BUDGET).map((w) => ({ mediaType: w.mediaType, tmdbId: w.tmdbId })),
    `list:${userId}`
  );
  return metas;
}

export function candidateOf(wanted: Wanted, meta: TitleMeta | undefined): Candidate | null {
  const { entry } = wanted;
  if (!entry && !meta) return null;
  const jellyfin = entry ? facetsFromJellyfin(entry) : [];
  return {
    key: wanted.key,
    mediaType: wanted.mediaType,
    tmdbId: wanted.tmdbId,
    title: entry?.name ?? meta!.title,
    year: meta?.year ?? entry?.ProductionYear ?? null,
    facets: meta ? mergeUniverseFacets(jellyfin, facetsFromTmdb(meta)) : jellyfin,
    voteAverage: meta?.voteAverage ?? entry?.communityRating ?? null,
    voteCount: meta?.voteCount ?? null,
    popularity: meta?.popularity ?? null,
    source: entry ? "library" : "tmdb_rec",
    jellyfinItemId: entry?.itemId ?? null,
    posterPath: meta?.posterPath ?? null,
  };
}

/** Note ces titres comme le pool l'a fait des siens (le banc compare les deux). */
export async function scoreAgainst(
  userId: string,
  anchors: { anchors: string | null } | null,
  pool: PoolPayload,
  candidates: Candidate[],
  library: LibraryIndex,
  profile: TasteVector,
  labels: Record<string, string>
): Promise<Map<string, Told>> {
  const taste = await preparePoolTaste(userId, anchors, library);
  applyNeighborSupport(candidates, taste);
  const { strategy } = taste;
  const basket = pool.entries.map((entry) => entry.candidate);
  if (strategy instanceof TasteScoringStrategy) {
    const themes = themeAversion(taste.anchors, taste.facetsOf, basket);
    if (pool.aversion) strategy.setAversion(pool.aversion as UniverseAversion, themes, formatAversion(taste.anchors, taste.facetsOf));
  }
  // Un pool d'avant n'a pas gardé son étalonnage : celui de ses titres en tient lieu jusqu'à sa relève.
  if (pool.scales && strategy instanceof TasteScoringStrategy) strategy.restoreScales(pool.scales);
  else strategy.calibrate?.(profile, basket.filter((c) => c.source !== "vigie"));
  const totals = pool.entries.map((entry) => entry.breakdown.total);
  const out = new Map<string, Told>();
  for (const [i, candidate] of candidates.entries()) {
    if (i > 0 && i % BATCH === 0) await new Promise((next) => setImmediate(next));
    const entry: PoolEntry = { candidate, breakdown: strategy.score(profile, candidate) };
    out.set(candidate.key, {
      match: matchAgainst(totals, entry.breakdown, profile.signalCount),
      why: whyOf(entry, labels, false, pool.lovedPeople),
    });
  }
  return out;
}

export async function matchTitles(userId: string, refs: readonly TitleRef[]): Promise<RecoTitles> {
  const ctx = await serveContext(userId);
  if (ctx.state !== "warming" && ctx.state !== "ready") return { state: ctx.state, titles: [] };
  const library = await getLibraryIndexMemo(userId);
  const resolved = resolve(refs, library);
  const allowed = await rightsFilterFor(userId, resolved.map((w) => ({ ...w, jellyfinItemId: w.entry?.itemId ?? null })));
  const wanted = resolved.filter((w) => allowed({ ...w, jellyfinItemId: w.entry?.itemId ?? null }));

  // Absent ou vieux, le pool se refait en fond ; sans lui, rien n'est encore classé.
  await poolStatus(userId, { kick: true });
  const pool = await readPool(userId);
  if (!pool || pool.entries.length === 0) return { state: ctx.state, titles: wanted.map((w) => ({ title: w.ref, match: null })) };

  // Un titre que le pool classe déjà garde SA note : celle que la page affiche.
  const ranked = new Map(pool.entries.map((entry) => [entry.candidate.key, entry]));
  const told = toldOf(userId, `${pool.generatedAt}|${ctx.profileComputedAt}`);
  for (const w of wanted) {
    const entry = ranked.get(w.key);
    if (entry?.match !== undefined) told.set(w.key, { match: entry.match, why: whyOf(entry, pool.labels, false, pool.lovedPeople) });
  }
  const unknown = wanted.filter((w) => !told.has(w.key));
  if (unknown.length > 0) {
    if (idfLoadedAt() === 0) await loadIdfFromDb();
    const metas = await metasOf(unknown, userId);
    const labels = { ...pool.labels };
    for (const meta of metas.values()) harvestLabels(meta, labels);
    const candidates = new Map<string, Candidate>();
    for (const w of unknown) {
      const candidate = candidateOf(w, metas.get(w.key));
      if (candidate) candidates.set(w.key, candidate);
    }
    const row = await getPrisma().tasteProfile.findUnique({ where: { jellyfinUserId: userId }, select: { anchors: true } });
    const scored = await scoreAgainst(userId, row, pool, [...candidates.values()], library, ctx.profile, labels);
    // Noté sans sa fiche, un titre se renote quand elle arrive.
    for (const [key, value] of scored) if (metas.has(key)) told.set(key, value);
    return { state: ctx.state, titles: wanted.map((w) => tell(w.ref, told.get(w.key) ?? scored.get(w.key))) };
  }
  return { state: ctx.state, titles: wanted.map((w) => tell(w.ref, told.get(w.key))) };
}

function tell(ref: string, told: Told | undefined): RecoTitleMatch {
  return { title: ref, match: told?.match ?? null, ...(told?.why.length ? { why: told.why } : {}) };
}
