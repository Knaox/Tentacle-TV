/**
 * Une bibliothèque de banc NEUTRE, composée des listes publiques de TMDB — sans
 * Jellyfin, sans le serveur ni les goûts de personne : les titres les plus votés, les
 * sorties récentes, le cinéma français, l'animation, l'animé, les séries coréennes et
 * pour enfants. Environ trois mille titres, comme une grande bibliothèque familiale.
 */
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { tmdbFetch } from "../../src/services/tmdb/client";
import { getCachedMetaMany, getTitleMeta, metaKey } from "../../src/services/tmdb/metaCache";
import type { TitleMeta } from "../../src/services/tmdb/metaCache";
import type { BenchLibraryEntry } from "../../src/services/reco/bench/benchPersona";

type MediaType = "movie" | "tv";
interface ListQuery {
  type: MediaType;
  pages: number;
  params: Record<string, string>;
}

const byVotes = { sort_by: "vote_count.desc", include_adult: "false" };
const year = (y: number) => ({ primary_release_year: String(y) });

const LISTS: ListQuery[] = [
  { type: "movie", pages: 55, params: byVotes },
  ...[2022, 2023, 2024, 2025, 2026].map((y) => ({ type: "movie" as const, pages: 4, params: { ...byVotes, ...year(y) } })),
  { type: "movie", pages: 12, params: { ...byVotes, with_original_language: "fr" } },
  { type: "movie", pages: 10, params: { ...byVotes, with_genres: "16" } },
  { type: "movie", pages: 10, params: { ...byVotes, with_genres: "27" } },
  { type: "movie", pages: 8, params: { ...byVotes, with_genres: "10749" } },
  { type: "movie", pages: 5, params: { ...byVotes, with_genres: "10752" } },
  { type: "movie", pages: 6, params: { ...byVotes, "primary_release_date.lte": "1979-12-31" } },
  { type: "movie", pages: 4, params: { ...byVotes, with_original_language: "ko" } },
  { type: "movie", pages: 5, params: { ...byVotes, with_original_language: "ja" } },
  { type: "movie", pages: 3, params: { ...byVotes, with_genres: "99" } },
  { type: "tv", pages: 30, params: byVotes },
  { type: "tv", pages: 13, params: { ...byVotes, with_genres: "16", with_original_language: "ja" } },
  { type: "tv", pages: 5, params: { ...byVotes, with_original_language: "ko" } },
  { type: "tv", pages: 4, params: { ...byVotes, with_original_language: "fr" } },
  { type: "tv", pages: 5, params: { ...byVotes, with_genres: "10762" } },
  { type: "tv", pages: 6, params: { ...byVotes, with_origin_country: "GB" } },
  { type: "tv", pages: 5, params: { ...byVotes, "first_air_date.gte": "2024-01-01" } },
];

const TICKS_PER_MINUTE = 600_000_000;

/** Des tâches bornées en parallèle : le client TMDB espace déjà les départs. */
export async function mapLimit<T, R>(items: readonly T[], limit: number, run: (item: T) => Promise<R>): Promise<R[]> {
  const out = new Array<R>(items.length);
  let next = 0;
  await Promise.all(Array.from({ length: limit }, async () => {
    while (next < items.length) {
      const i = next++;
      out[i] = await run(items[i]);
    }
  }));
  return out;
}

function entryOf(meta: TitleMeta): BenchLibraryEntry {
  return {
    itemId: `bench-${meta.mediaType}-${meta.tmdbId}`,
    name: meta.title,
    key: metaKey(meta.mediaType, meta.tmdbId),
    mediaType: meta.mediaType,
    tmdbId: meta.tmdbId,
    hasPrimaryImage: !!meta.posterPath,
    hasBackdrop: !!meta.backdropPath,
    communityRating: meta.voteAverage,
    Genres: meta.genres.map((g) => g.name),
    Studios: (meta.studios.length ? meta.studios : meta.networks).map((s) => ({ Name: s.name })),
    ProductionYear: meta.year ?? undefined,
    RunTimeTicks: (meta.runtimeMinutes ?? 0) > 0 ? meta.runtimeMinutes! * TICKS_PER_MINUTE : undefined,
    ProviderIds: { Tmdb: String(meta.tmdbId) },
    episodeCount: meta.mediaType === "tv" ? meta.episodeCount ?? 10 : 0,
  };
}

/** Les fiches demandées, du cache d'abord, de TMDB ensuite (et rangées au cache). */
export async function ensureMetas(refs: Array<{ mediaType: MediaType; tmdbId: number }>): Promise<Map<string, TitleMeta>> {
  const known = await getCachedMetaMany(refs);
  const absent = refs.filter((r) => !known.has(metaKey(r.mediaType, r.tmdbId)));
  const fetched = await mapLimit(absent, 12, (r) => getTitleMeta(r.mediaType, r.tmdbId, { priority: "background" }));
  for (const meta of fetched) if (meta) known.set(metaKey(meta.mediaType, meta.tmdbId), meta);
  return known;
}

export async function composeLibrary(file: string): Promise<number> {
  const pages = LISTS.flatMap((list) => Array.from({ length: list.pages }, (_, i) => ({ ...list, page: String(i + 1) })));
  const today = new Date().toISOString().slice(0, 10);
  const results = await mapLimit(pages, 12, async (p) => {
    const cap = p.type === "movie" ? "primary_release_date.lte" : "first_air_date.lte";
    const res = await tmdbFetch<{ results?: Array<{ id: number }> }>(`/discover/${p.type}`, { [cap]: today, ...p.params, page: p.page }, { priority: "background" }).catch(() => null);
    return (res?.results ?? []).map((r) => ({ mediaType: p.type, tmdbId: r.id }));
  });
  const refs = [...new Map(results.flat().map((r) => [metaKey(r.mediaType, r.tmdbId), r])).values()];
  const metas = await ensureMetas(refs);
  const entries = refs.map((r) => metas.get(metaKey(r.mediaType, r.tmdbId))).filter((m): m is TitleMeta => !!m).map(entryOf);
  writeFileSync(file, JSON.stringify(entries));
  return entries.length;
}

/** La bibliothèque, plus les titres donnés qu'elle n'a pas (l'historique d'un profil : il l'a regardé ici). */
export async function ensureLibraryHolds(library: BenchLibraryEntry[], keys: readonly string[]): Promise<BenchLibraryEntry[]> {
  const known = new Set(library.map((e) => e.key));
  const refs = [...new Set(keys)].filter((k) => !known.has(k)).map((k) => ({ mediaType: k.split(":")[0] as MediaType, tmdbId: Number(k.split(":")[1]) }));
  return [...library, ...[...(await ensureMetas(refs)).values()].map(entryOf)];
}

/**
 * La bibliothèque MOYENNE : la moitié de la grande, tirée une fois pour toutes sur la clé
 * du titre. Un serveur familial a mille à deux mille titres, pas trois mille — et un bon
 * conseil sur deux y est à demander.
 */
export function mediumLibrary(library: readonly BenchLibraryEntry[]): BenchLibraryEntry[] {
  return library.filter((e) => createHash("sha1").update(e.key).digest()[0] % 2 === 0);
}
