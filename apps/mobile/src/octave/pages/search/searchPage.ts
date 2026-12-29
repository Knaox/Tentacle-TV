/**
 * Octave mobile — UNE RECHERCHE VALIDÉE, tenue par le moteur (`octave.searchView`, `core/…/octave/search`) : il lit la bibliothèque
 * et l'extension, décide quand les résultats se montrent, garde chaque rangée à sa place, et dit la suite (`octave.searchChanged`).
 * L'écran garde ce qu'il montrait tant que la recherche d'après n'est pas prête.
 */
import { useRef } from "react";
import { useTranslation } from "react-i18next";
import { useQueryClient } from "@tanstack/react-query";
import { coreKey, useCoreEvent, useCoreQuery } from "@tentacle-tv/api-client";
import type { OctaveSearchPlaylist } from "@tentacle-tv/core/generated/octave/OctaveSearchPlaylist";
import type { OctaveSearchTop } from "@tentacle-tv/core/generated/octave/OctaveSearchTop";
import type { OctaveSearchView } from "@tentacle-tv/core/generated/octave/OctaveSearchView";
import type { ExternalMusicMood, ExternalMusicPlaylist, MusicAlbum, MusicArtist, MusicPlaylist, MusicTrack } from "@tentacle-tv/shared/music";

export type SearchFilter = "all" | "tracks" | "albums" | "artists" | "playlists";

export type SearchTop = Omit<OctaveSearchTop, "kind" | "item"> &
  ({ kind: "track"; item: MusicTrack } | { kind: "album"; item: MusicAlbum } | { kind: "artist"; item: MusicArtist } | { kind: "playlist"; item: ExternalMusicPlaylist });

export type SearchPlaylist = Omit<OctaveSearchPlaylist, "kind" | "playlist"> & ({ kind: "library"; playlist: MusicPlaylist } | { kind: "external"; playlist: ExternalMusicPlaylist });

/** La vue du moteur, ses rangées dans la forme du contrat de musique. */
export interface SearchPage extends Omit<OctaveSearchView, "filter" | "top" | "tracks" | "albums" | "artists" | "playlists" | "moods"> {
  filter: SearchFilter;
  top: SearchTop | null;
  tracks: MusicTrack[];
  albums: MusicAlbum[];
  artists: MusicArtist[];
  playlists: SearchPlaylist[];
  moods: ExternalMusicMood[];
}

const intentOf = (q: string, filter: string, lang: string) => ({ domain: "octave", type: "searchView", q, filter, lang }) as const;

/** `one` est-elle une suite de `other` (la même recherche, le même filtre) ? */
const later = (one: OctaveSearchView | null | undefined, other: OctaveSearchView) => !!one && one.run === other.run && one.filter === other.filter && one.revision > other.revision;

export interface AskedSearch {
  /** Ce qui se montre : cette recherche, ou la précédente tant qu'elle se prépare ; `null` : rien encore. */
  shown: SearchPage | null;
  /** Celle qui est demandée, montrée ou non. */
  asked: SearchPage | null;
  preparing: boolean;
}

/** `q` vide : rien à chercher. */
export function useSearchPage(q: string, filter: SearchFilter): AskedSearch {
  const { i18n } = useTranslation("music");
  const client = useQueryClient();
  const lang = i18n.language;
  const answer = useCoreQuery(q ? intentOf(q, filter, lang) : null);
  // La suite d'une recherche, quelle qu'elle soit : rangée avec sa question, l'écran qui la montre se redessine.
  const newest = useRef<OctaveSearchView | null>(null);
  useCoreEvent("octave", "searchChanged", ({ view }) => {
    if (view.q === q && view.filter === filter && view.lang === lang) newest.current = view;
    client.setQueryData<OctaveSearchView>(coreKey(intentOf(view.q, view.filter, view.lang)), (known) => (later(known, view) ? known : view));
  });
  const told = answer.data;
  const late = newest.current;
  // Une réponse partie avant sa suite n'efface pas la suite.
  const view = told && later(late, told) ? late : told;
  const asked = (view as SearchPage | undefined) ?? null;
  const last = useRef<SearchPage | null>(null);
  if (!q) last.current = null;
  else if (asked?.shown) last.current = asked;
  return { shown: last.current, asked, preparing: q !== "" && !asked?.shown };
}
