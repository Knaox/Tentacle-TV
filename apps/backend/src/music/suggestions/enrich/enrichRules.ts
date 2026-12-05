/**
 * Octave — les règles PURES d'Enrichir : où se place une suggestion dans la playlist (des places tirées au hasard,
 * réparties, puis STABLES), ce qu'il advient d'elle quand la playlist change, et quand elle se garde hors ligne.
 * Aucune lecture : des clés de titres et des suggestions en entrée.
 */

import type { MusicTrack } from "../../contract/musicTypes";

/** Une suggestion telle que le serveur la garde (`music_playlist_enrich.suggestionsJson`). */
export interface StoredSuggestion {
  id: string;
  /** La clé du titre (`jf:…`, `ext:…`) ; elle change si un titre d'extension arrive dans la bibliothèque. */
  key: string;
  /** Titre + premier artiste normalisés (`trackIdentity`). */
  identity: string;
  /** L'instantané du titre (un titre de la bibliothèque est relu dans l'index à chaque affichage). */
  track: MusicTrack;
  /** La clé du titre de la playlist après lequel elle se place ; `null` : tout en haut. */
  after: string | null;
  /** Les écoutes complètes comptées (le cœur pour la bibliothèque, la dernière valeur dite par l'extension sinon). */
  plays: number;
  /** Assez d'écoutes complètes un jour : se garde hors ligne avec la playlist, tant qu'elle vit. */
  kept: boolean;
}

/**
 * Les ancres de `count` suggestions dans une playlist de `entryKeys` : la playlist est coupée en `count` tranches
 * égales et une place est tirée dans chacune — réparties sur toute la longueur, jamais toutes au même endroit, et
 * jamais tout en haut (une playlist commence par un de SES titres). `random` rend [0, 1[.
 */
export function pickAnchors(entryKeys: readonly string[], count: number, random: () => number = Math.random): string[] {
  const n = entryKeys.length;
  if (n === 0 || count <= 0) return [];
  const anchors: string[] = [];
  for (let slot = 0; slot < count; slot++) {
    const from = Math.floor((slot * n) / count);
    const to = Math.max(from + 1, Math.floor(((slot + 1) * n) / count));
    const index = Math.min(n - 1, from + Math.floor(random() * (to - from)));
    anchors.push(entryKeys[index] as string);
  }
  return anchors;
}

/** FNV-1a : un texte → un entier (une place stable tirée de l'identifiant d'une suggestion). */
function hash(text: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return h >>> 0;
}

/**
 * La playlist a changé : une suggestion dont l'ancre n'y est plus en reçoit une autre, TIRÉE DE SON IDENTIFIANT
 * (la même à chaque lecture, sans rien écrire). Une playlist vidée : tout en haut. Rend les suggestions et si
 * l'une a changé.
 */
export function reanchor(suggestions: readonly StoredSuggestion[], entryKeys: readonly string[]): { suggestions: StoredSuggestion[]; changed: boolean } {
  const present = new Set(entryKeys);
  let changed = false;
  const out = suggestions.map((s) => {
    if (s.after !== null && present.has(s.after)) return s;
    const after = entryKeys.length > 0 ? (entryKeys[hash(s.id) % entryKeys.length] as string) : null;
    if (after === s.after) return s;
    changed = true;
    return { ...s, after };
  });
  return { suggestions: out, changed };
}

/** Les suggestions dont le titre est ENTRÉ dans la playlist (ou que le compte a refusé) la quittent. */
export function withoutPresent(suggestions: readonly StoredSuggestion[], gone: { keys: ReadonlySet<string>; identities: ReadonlySet<string> }): StoredSuggestion[] {
  return suggestions.filter((s) => !gone.keys.has(s.key) && !gone.identities.has(s.identity));
}

/** Assez d'écoutes complètes ? Un seuil absent (`null`) : jamais. Une fois gardée, elle le reste. */
export function isKept(suggestion: Pick<StoredSuggestion, "kept">, plays: number, keepAfterPlays: number | null): boolean {
  return suggestion.kept || (keepAfterPlays !== null && plays >= keepAfterPlays);
}

/** Les graines d'un tirage : les titres les plus écoutés de la playlist EN DERNIER (ils pèsent le plus), complétés au hasard. */
export function enrichSeeds(entries: readonly { key: string; plays: number }[], max: number, random: () => number = Math.random): string[] {
  const distinct = [...new Map(entries.map((e) => [e.key, e])).values()];
  if (distinct.length <= max) return distinct.sort((a, b) => a.plays - b.plays).map((e) => e.key);
  const byPlays = [...distinct].sort((a, b) => b.plays - a.plays);
  const top = byPlays.slice(0, Math.ceil(max / 2));
  const rest = byPlays.slice(top.length);
  for (let i = rest.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1));
    [rest[i], rest[j]] = [rest[j] as (typeof rest)[number], rest[i] as (typeof rest)[number]];
  }
  return [...rest.slice(0, max - top.length), ...top.reverse()].map((e) => e.key);
}

/** Les clés des tirages d'avant, bornées : « Autres suggestions » n'y revient pas tout de suite. */
export function rememberRecent(recent: readonly string[], dropped: readonly string[], max = 200): string[] {
  const out = [...new Set([...recent, ...dropped])];
  return out.length > max ? out.slice(out.length - max) : out;
}
