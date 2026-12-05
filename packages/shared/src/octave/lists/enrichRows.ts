/**
 * Octave — « Enrichir » une playlist (vague 4M, M-18), pur : les rangées AFFICHÉES d'une playlist enrichie, et ce
 * qu'une playlist gardée sur l'appareil garde de ses suggestions.
 *
 * - Les suggestions se placent par la règle du contrat (`placeEnrichSuggestions` : juste après leur titre d'ancrage,
 *   la même au bureau) : leur place est STABLE tant que le serveur garde le tirage.
 * - Une rangée suggérée n'est pas une entrée de la playlist : ni `entryId`, ni retrait, ni glisser ; elle porte sa
 *   suggestion (`ListRow.suggestion`).
 * - Hors ligne : une suggestion ne se garde avec sa playlist que si le serveur la dit `keepOffline` (assez d'écoutes
 *   complètes, le réglage de l'extension) ; les autres ne se transfèrent jamais.
 */

import { placeEnrichSuggestions, type MusicEnrichSuggestion, type MusicTrack } from "../../music";
import type { ListRow } from "../pendingMerge";

/** La clé d'une rangée suggérée : jamais celle d'une entrée (une suggestion peut redire un titre d'ailleurs). */
export const suggestionRowKey = (suggestionId: string): string => `suggestion:${suggestionId}`;

function suggestionRow(suggestion: MusicEnrichSuggestion): ListRow {
  const { id, after, plays, keepOffline } = suggestion;
  return { rowKey: suggestionRowKey(id), track: suggestion.track, pending: null, entryId: null, suggestion: { id, after, plays, keepOffline } };
}

/** Les rangées de la playlist (dans l'ordre affiché) et ses suggestions intercalées ; sans suggestion : les mêmes. */
export function enrichListRows(rows: readonly ListRow[], suggestions: readonly MusicEnrichSuggestion[]): readonly ListRow[] {
  if (suggestions.length === 0) return rows;
  return placeEnrichSuggestions(rows, (row) => row.track.key, suggestions).map((row) => (row.kind === "entry" ? row.entry : suggestionRow(row.suggestion)));
}

/**
 * Ce qu'une playlist GARDÉE garde : ses titres, plus les suggestions que le serveur dit `keepOffline`, à leur place.
 * Les autres suggestions ne se transfèrent jamais.
 */
export function keptPlaylistTracks(tracks: readonly MusicTrack[], suggestions: readonly MusicEnrichSuggestion[]): MusicTrack[] {
  const kept = suggestions.filter((suggestion) => suggestion.keepOffline);
  if (kept.length === 0) return [...tracks];
  return placeEnrichSuggestions(tracks, (track) => track.key, kept).map((row) => (row.kind === "entry" ? row.entry : row.suggestion.track));
}

/**
 * Un glisser dans la liste AFFICHÉE (suggestions comprises, web) → le même glisser entre les seules entrées de la
 * playlist. `null` : rien à faire — une suggestion ne se glisse pas (elle n'est pas dans la playlist), ou l'entrée
 * reste à son rang parmi les entrées.
 */
export function entryMove(rows: readonly ListRow[], from: number, to: number): { from: number; to: number } | null {
  if (!rows[from] || rows[from].suggestion) return null;
  const order = rows.map((_, index) => index);
  const [moved] = order.splice(from, 1);
  order.splice(Math.max(0, Math.min(to, order.length)), 0, moved as number);
  const entryFrom = rows.slice(0, from).filter((row) => !row.suggestion).length;
  const entryTo = order.filter((index) => !rows[index]?.suggestion).indexOf(moved as number);
  return entryFrom === entryTo ? null : { from: entryFrom, to: entryTo };
}
