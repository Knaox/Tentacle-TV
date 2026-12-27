/**
 * Octave mobile — tous les résultats, dans l'ordre du bureau (`layoutSearch`) : le meilleur, les titres, puis les albums, les artistes et
 * les playlists en rangées. « Tout voir » ne garde qu'une sorte.
 */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { searchAlbumOwnership, type AlbumOwnership } from "@tentacle-tv/api-client";
import type { SearchFilter, SearchLayout } from "@tentacle-tv/shared/octave";
import type { ExternalMusicPlaylist, MusicPlaylist } from "@tentacle-tv/shared/music";
import { Section } from "@/kit";
import { AlbumCard, ArtistCard, ExternalPlaylistCard, PlaylistCard } from "../ui/Cards";
import { Shelf, albumSelf } from "../ui/Shelf";
import { TrackList } from "../ui/TrackList";
import { TrackRowsSkeleton } from "../ui/ViewStates";
import { TopResultCard } from "./TopResultCard";
import { useTopPlayback } from "./topPlayback";

const TRACKS_WITHOUT_TOP = 8;
const ALBUMS_SHOWN = 12;
const ARTISTS_SHOWN = 8;

type AnyPlaylist = { lib: MusicPlaylist } | { ext: ExternalMusicPlaylist };

interface SearchAllViewProps {
  query: string;
  layout: SearchLayout;
  /** Ce que la bibliothèque a des albums d'ailleurs (jamais pâli s'il y est en partie), comme le bureau. */
  albumOwnership: ReadonlyMap<string, AlbumOwnership>;
  externalPending: boolean;
  onFilter: (filter: SearchFilter) => void;
}

export const SearchAllView = memo(function SearchAllView({ query, layout, albumOwnership, externalPending, onFilter }: SearchAllViewProps) {
  const { t } = useTranslation("music");
  const { top, sideTracks, albums, artists } = layout;
  const contextId = `search:${query}`;
  // La règle du bureau : un album lit l'album, une playlist la playlist (`topPlayback.ts`).
  const playTop = useTopPlayback(sideTracks, `${contextId}:top`);
  const tracks = top ? sideTracks : layout.tracks.slice(0, TRACKS_WITHOUT_TOP);
  const more = layout.tracks.length > tracks.length;
  const playlists: AnyPlaylist[] = [...layout.libraryPlaylists.map((lib) => ({ lib })), ...layout.externalPlaylists.map((ext) => ({ ext }))];
  return (
    <>
      {top ? <TopResultCard top={top} onPlay={() => playTop(top)} /> : null}
      {tracks.length > 0 ? (
        <Section title={t("search.tracks")} more={more ? t("search.seeAll") : undefined} onMore={() => onFilter("tracks")}>
          <TrackList tracks={tracks} contextId={top ? `${contextId}:side` : contextId} />
        </Section>
      ) : null}
      {externalPending ? <Section title={t("search.externalLoading")}><TrackRowsSkeleton count={4} /></Section> : null}
      <Shelf
        title={t("search.albums")} items={albums.slice(0, ALBUMS_SHOWN)} keyOf={(album) => album.key} albumOf={albumSelf} onSeeAll={albums.length > ALBUMS_SHOWN ? () => onFilter("albums") : undefined}
        render={(album, w) => <AlbumCard album={album} ownership={searchAlbumOwnership(album, albumOwnership)} width={w} />}
      />
      <Shelf title={t("search.artists")} items={artists.slice(0, ARTISTS_SHOWN)} keyOf={(artist) => artist.key} render={(artist, w) => <ArtistCard artist={artist} width={w} />} onSeeAll={artists.length > ARTISTS_SHOWN ? () => onFilter("artists") : undefined} />
      <Shelf
        title={t("search.playlists")} items={playlists} keyOf={(one) => ("lib" in one ? one.lib.jellyfinId : one.ext.key)}
        render={(one, w) => ("lib" in one ? <PlaylistCard playlist={one.lib} width={w} /> : <ExternalPlaylistCard playlist={one.ext} width={w} />)}
      />
    </>
  );
});
