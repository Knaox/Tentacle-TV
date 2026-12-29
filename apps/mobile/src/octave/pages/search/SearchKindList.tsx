/** Octave mobile — une seule sorte de résultats, en entier : les titres en liste, le reste en grille. Ne monte que ce qui se voit. */
import { memo, useCallback, useMemo, type ReactElement } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicAlbum, MusicArtist, MusicTrack } from "@tentacle-tv/shared/music";
import { useContentWidth, useKitSize } from "@/kit";
import { layoutGrid } from "@/kit/components/measures";
import type { OctavePageScroll } from "../../layout/useOctavePageScroll";
import { useShelfWarmup } from "../env/albumWarmupScope";
import { ownershipOf } from "../env/owned";
import { usePagesCurrentKey, usePagesPlayer } from "../env/pagesPlayer";
import { playRow } from "../env/playFrom";
import { useRowsProbe } from "../env/rowPlayability";
import { AlbumCard, ArtistCard, ExternalPlaylistCard, PlaylistCard } from "../ui/Cards";
import { MusicList } from "../ui/MusicPage";
import { TrackRow } from "../ui/TrackRow";
import { EmptyState, TrackRowsSkeleton } from "../ui/ViewStates";
import type { SearchPage, SearchPlaylist } from "./searchPage";

type Cell =
  | { kind: "track"; key: string; track: MusicTrack; index: number }
  | { kind: "album"; key: string; album: MusicAlbum }
  | { kind: "artist"; key: string; artist: MusicArtist }
  | { kind: "playlist"; key: string; one: SearchPlaylist };

interface SearchKindListProps {
  scroll: OctavePageScroll;
  /** Une seule sorte y est remplie : celle de son filtre. */
  page: SearchPage;
  header: ReactElement;
}

const albumOfCell = (cell: Cell): MusicAlbum | null => (cell.kind === "album" ? cell.album : null);
// La grille EST la page : sa vue n'a pas à se mesurer, seuls ses gestes comptent.
const gesturesOf = ({ ref: _ref, ...gestures }: ReturnType<typeof useShelfWarmup<Cell>>) => gestures;

const cellsOf = ({ filter, tracks, albums, artists, playlists }: SearchPage): Cell[] => {
  if (filter === "tracks") return tracks.map((track, index) => ({ kind: "track", key: track.key, track, index }));
  if (filter === "albums") return albums.map((album) => ({ kind: "album", key: album.key, album }));
  if (filter === "artists") return artists.map((artist) => ({ kind: "artist", key: artist.key, artist }));
  return playlists.map((one) => ({ kind: "playlist", key: one.kind === "library" ? one.playlist.jellyfinId : one.playlist.key, one }));
};

export const SearchKindList = memo(function SearchKindList({ scroll, page, header }: SearchKindListProps) {
  const { t } = useTranslation("music");
  const player = usePagesPlayer();
  const current = usePagesCurrentKey();
  const { pad } = useKitSize();
  const width = useContentWidth();
  const { filter, tracks, contextId, pending } = page;
  const cells = useMemo(() => cellsOf(page), [page]);
  useRowsProbe(tracks);
  const play = useCallback((index: number) => playRow(player, tracks, index, contextId), [contextId, tracks, player]);
  const grid = layoutGrid(width, pad, { columns: filter === "tracks" ? 1 : 2, min: 164, gap: pad ? 18 : 14, rowGap: pad ? 24 : 20 });
  const columns = filter === "tracks" ? 1 : grid.columns;
  const card = (cell: Cell) => {
    if (cell.kind === "album") return <AlbumCard album={cell.album} ownership={ownershipOf(cell.album)} width={grid.cell} />;
    if (cell.kind === "artist") return <ArtistCard artist={cell.artist} width={grid.cell} />;
    if (cell.kind !== "playlist") return null;
    return cell.one.kind === "library" ? <PlaylistCard playlist={cell.one.playlist} width={grid.cell} /> : <ExternalPlaylistCard playlist={cell.one.playlist} width={grid.cell} />;
  };
  const warmup = useShelfWarmup<Cell>(filter === "albums" ? albumOfCell : undefined, true);
  return (
    <MusicList
      page={scroll} root key={`${filter}:${columns}`} {...gesturesOf(warmup)} data={cells} keyExtractor={(cell) => cell.key} numColumns={columns} columnWrapperStyle={columns > 1 ? { gap: grid.gap } : undefined}
      renderItem={({ item }) => (item.kind === "track"
        ? <TrackRow track={item.track} index={item.index} list={tracks} contextId={contextId} playing={current === item.track.key} onPlay={play} />
        : <View style={{ width: grid.cell, marginBottom: grid.rowGap }}>{card(item)}</View>)}
      ListHeaderComponent={header} ListFooterComponent={pending ? <TrackRowsSkeleton count={6} /> : null}
      ListEmptyComponent={pending ? null : <EmptyState icon="magnifying_glass_minus-regular" title={t("search.kindEmpty", { query: page.q })} />}
      maxToRenderPerBatch={10} windowSize={7}
    />
  );
});
