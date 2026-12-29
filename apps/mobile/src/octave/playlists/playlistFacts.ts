/**
 * Octave mobile — ce que le moteur pose sur chaque playlist qu'il rend (`core/…/octave/lists/people.rs`) : ce que ce compte y
 * peut, qui l'a, son total, attentes comprises. Une playlist qui ne vient pas de lui (une copie gardée d'avant) : ce que sa
 * propriété en dit.
 */
import type { MusicPlaylist, MusicPlaylistPerson } from "@tentacle-tv/shared/music";

interface ToldPlaylist {
  canAdd?: boolean;
  canRemove?: boolean;
  isShared?: boolean;
  isMember?: boolean;
  people?: readonly MusicPlaylistPerson[];
  total?: number;
}

export interface PlaylistFacts {
  canAdd: boolean;
  canRemove: boolean;
  isShared: boolean;
  isMember: boolean;
  /** Les autres personnes qui y ont accès, propriétaire en tête. */
  people: readonly MusicPlaylistPerson[];
  total: number;
}

const NOBODY: readonly MusicPlaylistPerson[] = [];

export function playlistFacts(playlist: MusicPlaylist | null | undefined): PlaylistFacts {
  const told = (playlist ?? {}) as ToldPlaylist;
  const mine = playlist?.editable === true;
  return {
    canAdd: told.canAdd ?? mine,
    canRemove: told.canRemove ?? mine,
    isShared: told.isShared ?? false,
    isMember: told.isMember ?? false,
    people: told.people ?? NOBODY,
    total: told.total ?? playlist?.trackCount ?? 0,
  };
}
