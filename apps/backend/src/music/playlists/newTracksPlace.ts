/**
 * Octave — OÙ entre un titre ajouté à une playlist, d'après le réglage DE LA PLAYLIST (capacité
 * `music.newTracksPlace`, vague 4L, L-8 : « je voudrais le comportement de YouTube Music : quand on ajoute une
 * musique, on choisit si elle s'ajoute en bas ou en haut »). Pur.
 *
 * Le serveur l'applique à TOUT ajout : Octave (web, bureau, mobile — un client d'avant qui demande « en tête » par
 * `music.addOnTop` aussi), l'extension qui fait venir un titre (`sourcePlacement.ts`). Un ajout SANS position reste
 * à la fin (dupliquer, ajouts par lots). Une playlist partagée aussi (12/12 : un ajout y allait en bas) — en tête de
 * Jellyfin, il entre en tête de l'ordre de chacun (`applyCustomOrder`, `newcomers` = `end`).
 */

import type { MusicNewTracksPlace } from "../contract/musicTypes";

/** Une ligne absente : en tête, comme depuis `music.addOnTop`. */
export const DEFAULT_NEW_TRACKS: MusicNewTracksPlace = "top";

/** Une place IMPOSÉE par le client (« En tête » d'un menu), au-dessus du réglage. */
export type ExplicitPlace = "top" | "end";

export function parseNewTracks(raw: unknown): MusicNewTracksPlace | null {
  return raw === "top" || raw === "bottom" ? raw : null;
}

export function parseExplicitPlace(raw: unknown): ExplicitPlace | undefined | null {
  if (raw === undefined || raw === null) return undefined;
  return raw === "top" || raw === "end" ? raw : null;
}

/**
 * La position d'un ajout (`undefined` : la fin) : une place imposée d'abord ; sans position, la fin, comme toujours
 * (« Dupliquer » ajoute par lots à la fin : un client d'avant aussi) ; une position DANS la playlist, telle quelle ;
 * 0 — ce que tout client demande pour « un ajout » depuis `music.addOnTop` — : le réglage.
 */
export function entryPosition(position: number | undefined, place: ExplicitPlace | undefined, setting: MusicNewTracksPlace): number | undefined {
  if (place === "top") return 0;
  if (place === "end" || position === undefined) return undefined;
  if (position > 0) return position;
  return setting === "bottom" ? undefined : 0;
}
