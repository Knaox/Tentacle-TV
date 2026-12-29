/**
 * Octave mobile — un rayon de la bibliothèque en RANGÉES de colonnes : « Vos favoris » (titre, puis ses cartes), puis le reste
 * sous son propre titre (« Tous les albums »…). Une liste virtualisée à colonnes ne sait pas faire tenir un titre sur toute sa
 * largeur : on lui donne des rangées toutes faites. Sans favori, pas de titre. PUR : l'ordre et le partage sont ceux du moteur
 * (`octave.libraryView`), ceci ne fait que poser.
 */

import type { OctaveLibraryItem } from "@tentacle-tv/core/generated/octave/OctaveLibraryItem";
import type { MusicAlbum, MusicArtist, MusicShelfPlaylist } from "@tentacle-tv/shared/music";

/** Un élément d'un rayon, sous la forme du contrat de musique. */
export type LibraryItem = { key: string } & ({ kind: "album"; album: MusicAlbum } | { kind: "artist"; artist: MusicArtist } | { kind: "playlist"; entry: MusicShelfPlaylist });

export type LibrarySectionId = "favorites" | "rest";

export type LibraryRow<T> =
  | { type: "title"; key: string; section: LibrarySectionId; count: number }
  | { type: "cards"; key: string; section: LibrarySectionId; items: T[] };

/** Des pages bout à bout ; un élément glissé d'une page à l'autre entre deux lectures n'y est qu'une fois. */
export function itemsOf(pages: readonly (readonly OctaveLibraryItem[])[]): LibraryItem[] {
  const shown = new Map<string, LibraryItem>();
  for (const item of pages.flat()) if (!shown.has(item.key)) shown.set(item.key, item as unknown as LibraryItem);
  return [...shown.values()];
}

export function buildLibraryRows<T extends { key: string }>(input: { favorites: readonly T[]; rest: readonly T[]; columns: number }): LibraryRow<T>[] {
  const { favorites, rest } = input;
  const columns = Math.max(1, input.columns);
  const rows: LibraryRow<T>[] = [];
  const pack = (section: LibrarySectionId, items: readonly T[]) => {
    for (let i = 0; i < items.length; i += columns) {
      const chunk = items.slice(i, i + columns);
      rows.push({ type: "cards", key: `${section}:${chunk[0]!.key}`, section, items: chunk });
    }
  };
  if (favorites.length > 0) {
    rows.push({ type: "title", key: "title:favorites", section: "favorites", count: favorites.length });
    pack("favorites", favorites);
    if (rest.length > 0) rows.push({ type: "title", key: "title:rest", section: "rest", count: rest.length });
  }
  pack("rest", rest);
  return rows;
}

/** `items` après un glisser : `key` à l'index `to`. Une clé absente ne change rien. */
export function movedTo<T extends { key: string }>(items: readonly T[], key: string, to: number): T[] {
  const moved = items.find((item) => item.key === key);
  if (!moved) return [...items];
  const next = items.filter((item) => item !== moved);
  next.splice(Math.max(0, Math.min(to, next.length)), 0, moved);
  return next;
}
