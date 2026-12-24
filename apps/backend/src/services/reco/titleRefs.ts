import { RECO_TITLES_MAX } from "./recoPageTypes";

/** Un titre demandé : un identifiant Jellyfin, ou une clé TMDB. `ref` : ce que le client a écrit. */
export type TitleRef =
  | { ref: string; itemId: string }
  | { ref: string; mediaType: "movie" | "tv"; tmdbId: number };

const ITEM_ID = /^[0-9a-f]{32}$/;
const TMDB_KEY = /^(movie|tv):([1-9]\d{0,9})$/;

/**
 * Pur : la liste demandée, sans doublon ; null si elle n'en est pas une, ou si elle est trop longue. Une
 * référence illisible est sautée : elle sera absente de la réponse, comme un titre que le compte ne voit pas.
 */
export function parseTitleRefs(raw: unknown): TitleRef[] | null {
  if (!Array.isArray(raw) || raw.length > RECO_TITLES_MAX) return null;
  const out = new Map<string, TitleRef>();
  for (const ref of raw) {
    if (typeof ref !== "string" || out.has(ref)) continue;
    const key = TMDB_KEY.exec(ref);
    if (key) {
      out.set(ref, { ref, mediaType: key[1] as "movie" | "tv", tmdbId: Number(key[2]) });
      continue;
    }
    // Jellyfin écrit ses identifiants avec ou sans tirets, selon la route.
    const itemId = ref.replace(/-/g, "").toLowerCase();
    if (ITEM_ID.test(itemId)) out.set(ref, { ref, itemId });
  }
  return [...out.values()];
}
