/**
 * Octave mobile — ce que la bibliothèque a DÉJÀ parmi ce qui est montré d'ailleurs. Le moteur l'a reconnu en rendant la liste
 * (`octave/rows/owned.rs`) : une page (album, artiste, playlist, ambiance) porte déjà le titre et l'album de la bibliothèque ;
 * une recherche, qui ne doit pas bouger sous les yeux, les porte à côté (`owned`), et c'est ici qu'on les montre à leur place.
 * Une attente d'une playlist se demande pour SA liste (`octave.waitingOwned`).
 */
import { useMemo } from "react";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { ExternalMusicTop, MusicAlbum, MusicTrack } from "@tentacle-tv/shared/music";
import { libraryFirst, type ListRow, type ShownExternalLists } from "@tentacle-tv/shared/octave";

/** `full` : l'album de la bibliothèque ; `partial` : celui d'ailleurs, dont une partie est déjà là. */
export type AlbumOwnership = "full" | "partial";

interface OwnedMark {
  owned?: { track?: MusicTrack; album?: MusicAlbum; coverage?: AlbumOwnership };
}

const markOf = (item: object) => (item as OwnedMark).owned;

/** Un album d'une page, et sa pastille. */
export const ownershipOf = (album: MusicAlbum): AlbumOwnership | null => (album as MusicAlbum & { ownership?: AlbumOwnership }).ownership ?? null;

/** L'album de la bibliothèque qui EST celui-ci, en entier : la page s'y rend. */
export const libraryAlbumOf = (album: MusicAlbum | null | undefined): string | null => (album as { libraryAlbumId?: string | null } | null | undefined)?.libraryAlbumId ?? null;

/** Dans une liste qui MÊLE (recherche) : reconnu, ou de la bibliothèque d'emblée. */
export const searchAlbumOwnership = (album: MusicAlbum, marks: ReadonlyMap<string, AlbumOwnership>): AlbumOwnership | null => marks.get(album.key) ?? (album.jellyfinId !== null ? "full" : null);

/** Combien de ces titres sont dans la bibliothèque. */
export const ownedCount = (tracks: readonly MusicTrack[]): number => tracks.filter((track) => track.availability === "library").length;

const shownTrack = (track: MusicTrack): MusicTrack => markOf(track)?.track ?? track;

export interface OwnedLists {
  lists: ShownExternalLists | null;
  /** La pastille de chaque carte d'album reconnue, par clé de la carte MONTRÉE. */
  albumOwnership: ReadonlyMap<string, AlbumOwnership>;
}

/** La section de l'extension d'une recherche, avec ce que la bibliothèque a. PUR. */
export function ownedLists(lists: ShownExternalLists | null): OwnedLists {
  const marks = new Map<string, AlbumOwnership>();
  if (!lists) return { lists, albumOwnership: marks };
  const shownAlbum = (album: MusicAlbum): MusicAlbum => {
    const { album: own, coverage } = markOf(album) ?? {};
    const shown = coverage === "full" && own ? own : album;
    if (coverage) marks.set(shown.key, coverage);
    return shown;
  };
  const topOf = (top: ExternalMusicTop): ExternalMusicTop => {
    if (top.kind === "track") return { ...top, track: shownTrack(top.track) };
    if (top.kind === "playlist") return top;
    const tracks = top.tracks?.map(shownTrack);
    return top.kind === "album" ? { ...top, album: shownAlbum(top.album), tracks } : { ...top, tracks };
  };
  // Deux parutions d'ailleurs pour le même album de la bibliothèque : une carte.
  const albums = new Map(lists.albums.map(shownAlbum).map((album) => [album.key, album]));
  return {
    lists: { ...lists, top: lists.top ? topOf(lists.top) : null, tracks: lists.tracks.map(shownTrack), albums: [...albums.values()] },
    albumOwnership: marks,
  };
}

export const useOwnedLists = (lists: ShownExternalLists | null): OwnedLists => useMemo(() => ownedLists(lists), [lists]);

/** « Jellyfin fait foi » : une attente de cette liste (« liked », une playlist) que la bibliothèque a se montre comme elle. */
export function useLibraryFirstRows(list: string, rows: readonly ListRow[]): readonly ListRow[] {
  const waiting = rows.some((row) => row.pending);
  const { data } = useCoreQuery(waiting ? { domain: "octave", type: "waitingOwned", list } : null);
  return useMemo(() => (data?.length ? libraryFirst(rows, new Map(data.map(({ key, track }) => [key, track as unknown as MusicTrack]))) : rows), [data, rows]);
}
