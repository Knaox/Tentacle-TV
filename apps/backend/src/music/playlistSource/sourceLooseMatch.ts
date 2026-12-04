/**
 * Octave — reconnaître un élément d'une playlist importée parmi les titres de SA source, en monde CLOS (pur).
 *
 * LA règle du cœur (`bestTrackMatch`) cherche un titre dans toute une bibliothèque : elle exige un artiste commun.
 * Or la source et Jellyfin écrivent souvent l'artiste dans deux écritures (« 田中明 » chez Apple Music,
 * « Akira Tanaka » dans les étiquettes de Lidarr), et parfois le titre (« 夜明けの歌 » / « Yoake no Uta ») —
 * relevé du 27/10 sur une playlist importée : 26 des 153 entrées sans artiste commun. Ici, les candidats ne
 * sont que les titres ENCORE LIBRES de la source de cette playlist, et l'élément y est entré pour l'un d'eux :
 * on peut se fier
 * — au même titre de base (sans parenthèses ni crochets ni ponctuation) avec une durée proche, le même album ou un
 * artiste commun ;
 * — sinon à une durée quasi identique (± 1 s), si UN seul titre libre l'a.
 * Jamais quand les deux côtés écrivent l'artiste (ou le titre) dans la MÊME écriture et qu'il DIFFÈRE : ce n'est plus une
 * autre écriture, c'est une autre chanson (L-16, 04/12 : « Jane » de Secret Service, livré par Lidarr, tenait la place
 * de « Jane! » de The Long Faces — même titre de base, même album de base, 3,9 s d'écart).
 */

import type { IndexRow } from "../index/indexTypes";
import type { SourceSlot } from "./sourceRecord";

/** Un titre ou un album réduit à ses lettres et chiffres (toute écriture), sans ce qui est entre parenthèses. */
export function baseTitle(value: string): string {
  return value
    .normalize("NFKD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/\([^)]*\)|\[[^\]]*\]/g, " ")
    .replace(/\s[-–—]\s.*$/, "")
    .replace(/[^\p{L}\p{N}]+/gu, "");
}

const NEAR_MS = 3_000;
const SAME_MS = 1_000;

const gap = (slot: SourceSlot, row: IndexRow): number =>
  slot.durationMs !== null && row.durationMs !== null ? Math.abs(slot.durationMs - row.durationMs) : Number.POSITIVE_INFINITY;

/** Que des lettres latines (les autres écritures ne se comparent pas lettre à lettre : « 田中明 » / « Akira Tanaka »). */
const latin = (value: string): boolean => /\p{L}/u.test(value) && !/(?!\p{Script=Latin})\p{L}/u.test(value);

/** Les mots d'un nom, sans ceux qui ne disent rien de l'artiste (« The », « feat. »). */
const FILLER = new Set(["the", "and", "feat", "ft", "featuring", "with", "les", "le", "la"]);
const words = (value: string): string[] =>
  value
    .normalize("NFKD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter((w) => w.length > 0 && !FILLER.has(w));

/** Les deux côtés nomment-ils un artiste dans la même écriture sans un mot en commun : un AUTRE artiste. */
function otherArtist(slot: SourceSlot, row: IndexRow): boolean {
  const own = row.artists.map((a) => a.name).filter((name) => latin(name));
  const theirs = slot.artists.filter((name) => latin(name));
  if (own.length === 0 || theirs.length === 0) return false;
  const known = new Set(own.flatMap(words));
  return !theirs.flatMap(words).some((w) => known.has(w));
}

/** Les deux titres s'écrivent dans la même écriture et n'ont pas le même titre de base : un AUTRE titre. */
const otherTitle = (slot: SourceSlot, row: IndexRow): boolean =>
  latin(slot.title) && latin(row.name) && baseTitle(slot.title) !== baseTitle(row.name);

function sameArtist(slot: SourceSlot, row: IndexRow): boolean {
  const own = new Set(row.artists.map((a) => baseTitle(a.name)).filter(Boolean));
  return slot.artists.some((name) => own.has(baseTitle(name)));
}

function sameAlbum(slot: SourceSlot, row: IndexRow): boolean {
  return slot.album !== null && row.albumName !== null && baseTitle(slot.album) !== "" && baseTitle(slot.album) === baseTitle(row.albumName);
}

/** Le titre libre de même titre de base (durée proche, même album ou artiste commun) ; le plus proche en durée. */
export function namedSlot(free: readonly SourceSlot[], row: IndexRow): SourceSlot | null {
  const title = baseTitle(row.name);
  const named = title
    ? free.filter(
        (s) => baseTitle(s.title) === title && !otherArtist(s, row) && (gap(s, row) <= NEAR_MS || sameAlbum(s, row) || sameArtist(s, row)),
      )
    : [];
  return named.length > 0 ? [...named].sort((a, b) => gap(a, row) - gap(b, row) || a.rank - b.rank)[0]! : null;
}

/** Le SEUL titre libre de durée quasi identique (± 1 s) : un titre écrit dans une autre écriture — jamais un autre titre
 * ni un autre artiste écrits dans la même. */
export function timedSlot(free: readonly SourceSlot[], row: IndexRow): SourceSlot | null {
  const timed = free.filter((s) => gap(s, row) <= SAME_MS);
  const only = timed.length === 1 ? timed[0]! : null;
  return only && !otherTitle(only, row) && !otherArtist(only, row) ? only : null;
}

/** Le titre libre de la source que cet élément est, en monde clos ; `null` si rien ne le dit sûrement. */
export function looseSlot(free: readonly SourceSlot[], row: IndexRow): SourceSlot | null {
  return namedSlot(free, row) ?? timedSlot(free, row);
}
