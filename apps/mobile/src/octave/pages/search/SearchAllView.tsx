/**
 * Octave mobile — tous les résultats, dans l'ordre du bureau, rangés et coupés par le moteur (`octave.searchView`) : le meilleur, les
 * titres, puis les albums, les artistes et les playlists en rangées. « Tout voir » ne garde qu'une sorte.
 */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { Section } from "@/kit";
import { ownershipOf } from "../env/owned";
import { AlbumCard, ArtistCard, ExternalPlaylistCard, PlaylistCard } from "../ui/Cards";
import { Shelf, albumSelf } from "../ui/Shelf";
import { TrackList } from "../ui/TrackList";
import { TrackRowsSkeleton } from "../ui/ViewStates";
import type { SearchFilter, SearchPage } from "./searchPage";
import { TopResultCard } from "./TopResultCard";
import { useTopPlayback } from "./topPlayback";

interface SearchAllViewProps {
  page: SearchPage;
  onFilter: (filter: SearchFilter) => void;
}

export const SearchAllView = memo(function SearchAllView({ page, onFilter }: SearchAllViewProps) {
  const { t } = useTranslation("music");
  const { top, tracks, albums, artists, playlists } = page;
  const playTop = useTopPlayback(page);
  return (
    <>
      {top ? <TopResultCard top={top} onPlay={playTop} /> : null}
      {tracks.length > 0 ? (
        <Section title={t("search.tracks")} more={page.moreTracks ? t("search.seeAll") : undefined} onMore={() => onFilter("tracks")}>
          <TrackList tracks={tracks} contextId={page.contextId} />
        </Section>
      ) : null}
      {page.externalPending ? <Section title={t("search.externalLoading")}><TrackRowsSkeleton count={4} /></Section> : null}
      <Shelf
        title={t("search.albums")} items={albums} keyOf={(album) => album.key} albumOf={albumSelf} onSeeAll={page.moreAlbums ? () => onFilter("albums") : undefined}
        render={(album, w) => <AlbumCard album={album} ownership={ownershipOf(album)} width={w} />}
      />
      <Shelf title={t("search.artists")} items={artists} keyOf={(artist) => artist.key} render={(artist, w) => <ArtistCard artist={artist} width={w} />} onSeeAll={page.moreArtists ? () => onFilter("artists") : undefined} />
      <Shelf
        title={t("search.playlists")} items={playlists} keyOf={(one) => (one.kind === "library" ? one.playlist.jellyfinId : one.playlist.key)}
        render={(one, w) => (one.kind === "library" ? <PlaylistCard playlist={one.playlist} width={w} /> : <ExternalPlaylistCard playlist={one.playlist} width={w} />)}
      />
    </>
  );
});
