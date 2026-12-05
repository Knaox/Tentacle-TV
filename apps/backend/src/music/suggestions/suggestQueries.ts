/**
 * Octave — ce que les suggestions LISENT de l'index local et de Jellyfin : les titres d'un groupe d'artistes (un
 * seul balayage), un échantillon de la bibliothèque, les écoutes du compte et les genres des graines. Rien d'un
 * droit ici : les lignes passent ensuite par `visibleRows` (`suggestLibrary.ts`).
 */

import { getPrisma } from "../../services/db";
import type { IndexRow } from "../index/indexTypes";
import { fromDb, type DbRow } from "../index/rowCodec";
import { jfAdmin, normalizeId, q, type JfItemsPage } from "../jellyfin/musicJellyfin";

/** Jellyfin répond vite ou pas du tout : une suggestion n'attend pas un Jellyfin lent, l'index suffit. */
const JELLYFIN_TIMEOUT_MS = 4_000;
const TASTE_TTL_MS = 5 * 60_000;
const TASTE_MAX = 300;
const GENRES_MAX = 5_000;

/** Un échantillon AU HASARD des titres crédités à l'un de ces artistes (éléments Jellyfin) — un balayage pour tous. */
export async function tracksCreditedToAny(artistIds: readonly string[], limit: number): Promise<IndexRow[]> {
  if (artistIds.length === 0) return [];
  const rows = await getPrisma().$queryRawUnsafe<DbRow[]>(
    `SELECT * FROM "music_items" WHERE "kind" = 'track'
       AND EXISTS (SELECT 1 FROM json_each("artistsJson") WHERE json_extract(value, '$.id') IN (${artistIds.map(() => "?").join(", ")}))
     ORDER BY RANDOM() LIMIT ?`,
    ...artistIds,
    limit,
  );
  return rows.map(fromDb);
}

/** Des titres de la bibliothèque, au hasard (le tri ne porte que sur les identifiants). */
export async function randomTracks(limit: number): Promise<IndexRow[]> {
  const rows = await getPrisma().$queryRawUnsafe<DbRow[]>(
    `SELECT * FROM "music_items" WHERE "id" IN (SELECT "id" FROM "music_items" WHERE "kind" = 'track' ORDER BY RANDOM() LIMIT ?)`,
    limit,
  );
  return rows.map(fromDb);
}

const BATCH = 500;

/**
 * L'IDENTITÉ de ces éléments (nom et premier artiste), sans lire les lignes entières : une playlist de dix mille
 * titres à écarter ne charge que trois colonnes.
 */
export async function identityParts(ids: readonly string[]): Promise<{ id: string; name: string; artist: string | null }[]> {
  const out: { id: string; name: string; artist: string | null }[] = [];
  const prisma = getPrisma();
  for (let i = 0; i < ids.length; i += BATCH) {
    const batch = ids.slice(i, i + BATCH);
    const rows = await prisma.$queryRawUnsafe<{ id: string; name: string; artist: string | null; albumArtist: string | null }[]>(
      `SELECT "id", "name", json_extract("artistsJson", '$[0].name') AS "artist", "albumArtist" FROM "music_items"
       WHERE "kind" = 'track' AND "id" IN (${batch.map(() => "?").join(", ")})`,
      ...batch,
    );
    for (const row of rows) out.push({ id: row.id, name: row.name, artist: row.artist ?? row.albumArtist });
  }
  return out;
}

export interface PlayedIds {
  /** Les titres écoutés, le plus récent d'abord. */
  recent: string[];
  /** Les titres les plus écoutés. */
  most: string[];
}

const tasteMemo = new Map<string, { at: number; value: PlayedIds }>();

async function playedIds(userId: string, libraryId: string, sortBy: string, limit: number): Promise<string[] | null> {
  const result = await jfAdmin<JfItemsPage>(
    `/Items?userId=${q(userId)}&ParentId=${q(libraryId)}&Recursive=true&IncludeItemTypes=Audio&Filters=IsPlayed&SortBy=${sortBy}&SortOrder=Descending&Limit=${limit}&Fields=&EnableImages=false&EnableUserData=false`,
    { timeoutMs: JELLYFIN_TIMEOUT_MS },
  );
  return result.ok ? (result.data.Items ?? []).map((i) => normalizeId(i.Id)) : null;
}

/** Les écoutes du compte (identifiants seuls), gardées cinq minutes ; Jellyfin muet : la dernière valeur, sinon rien. */
export async function playedByAccount(userId: string, libraryId: string): Promise<PlayedIds> {
  const key = normalizeId(userId);
  const known = tasteMemo.get(key);
  if (known && Date.now() - known.at < TASTE_TTL_MS) return known.value;
  const [recent, most] = await Promise.all([playedIds(userId, libraryId, "DatePlayed", 100), playedIds(userId, libraryId, "PlayCount,DatePlayed", 60)]);
  if (recent === null || most === null) return known?.value ?? { recent: recent ?? [], most: most ?? [] };
  const value = { recent, most };
  if (tasteMemo.size >= TASTE_MAX) tasteMemo.delete(tasteMemo.keys().next().value as string);
  tasteMemo.set(key, { at: Date.now(), value });
  return value;
}

/** Les genres d'un titre ne changent guère : gardés par élément (l'index local ne les porte pas). */
const genreMemo = new Map<string, string[]>();

interface JfGenreItem {
  Id?: string;
  Genres?: string[];
}

/** Les genres de ces titres, les plus fréquents d'abord ; aucun si Jellyfin est muet. */
export async function genresOfTracks(userId: string, itemIds: readonly string[]): Promise<string[]> {
  const missing = itemIds.filter((id) => !genreMemo.has(id));
  if (missing.length > 0) {
    const result = await jfAdmin<{ Items?: JfGenreItem[] }>(
      `/Items?userId=${q(userId)}&Ids=${missing.map(q).join(",")}&Fields=Genres&EnableImages=false&EnableUserData=false`,
      { timeoutMs: JELLYFIN_TIMEOUT_MS },
    );
    if (result.ok) {
      for (const item of result.data.Items ?? []) {
        if (!item.Id) continue;
        if (genreMemo.size >= GENRES_MAX) genreMemo.delete(genreMemo.keys().next().value as string);
        genreMemo.set(normalizeId(item.Id), (item.Genres ?? []).filter((g) => typeof g === "string" && g.length > 0 && g.length <= 80));
      }
    }
  }
  const count = new Map<string, number>();
  for (const id of itemIds) for (const genre of genreMemo.get(id) ?? []) count.set(genre, (count.get(genre) ?? 0) + 1);
  return [...count.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).map(([genre]) => genre);
}

/** Des titres de ces genres, au hasard, tels que Jellyfin les montre à ce compte (identifiants seuls). */
export async function trackIdsOfGenres(userId: string, libraryId: string, genres: readonly string[], limit: number): Promise<string[]> {
  if (genres.length === 0) return [];
  const result = await jfAdmin<JfItemsPage>(
    `/Items?userId=${q(userId)}&ParentId=${q(libraryId)}&Recursive=true&IncludeItemTypes=Audio&Genres=${genres.map(q).join("%7C")}&SortBy=Random&Limit=${limit}&Fields=&EnableImages=false&EnableUserData=false`,
    { timeoutMs: JELLYFIN_TIMEOUT_MS },
  );
  return result.ok ? (result.data.Items ?? []).map((i) => normalizeId(i.Id)) : [];
}

export function resetSuggestQueriesForTests(): void {
  tasteMemo.clear();
  genreMemo.clear();
}
