/** Octave mobile — une seule sorte de résultats, en entier : les titres en liste, le reste en grille. Ne monte que ce qui se voit. */
import { memo, useCallback, useMemo, type ReactElement } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { layoutSearch, type SearchFilter, type ShownExternalLists } from "@tentacle-tv/shared/octave";
import { searchAlbumOwnership, usePlayabilityProbe, type AlbumOwnership } from "@tentacle-tv/api-client";
import type { ExternalMusicPlaylist, MusicAlbum, MusicArtist, MusicPlaylist, MusicSearchResponse, MusicTrack } from "@tentacle-tv/shared/music";
import { useContentWidth, useKitSize } from "@/kit";
import { layoutGrid } from "@/kit/components/measures";
import type { OctavePageScroll } from "../../layout/useOctavePageScroll";
import { useShelfWarmup } from "../env/albumWarmupScope";
import { useOctavePagesProvider } from "../env/pagesEnv";
import { usePagesCurrentKey, usePagesPlayer } from "../env/pagesPlayer";
import { playRow } from "../env/playFrom";
import { AlbumCard, ArtistCard, ExternalPlaylistCard, PlaylistCard } from "../ui/Cards";
import { MusicList } from "../ui/MusicPage";
import { TrackRow } from "../ui/TrackRow";
import { EmptyState, TrackRowsSkeleton } from "../ui/ViewStates";

type Cell =
  | { kind: "track"; key: string; track: MusicTrack; index: number }
  | { kind: "album"; key: string; album: MusicAlbum }
  | { kind: "artist"; key: string; artist: MusicArtist }
  | { kind: "playlist"; key: string; playlist: MusicPlaylist }
  | { kind: "external"; key: string; playlist: ExternalMusicPlaylist };

interface SearchKindListProps {
  page: OctavePageScroll;
  query: string;
  filter: Exclude<SearchFilter, "all">;
  library: MusicSearchResponse | null;
  external: ShownExternalLists | null;
  albumOwnership: ReadonlyMap<string, AlbumOwnership>;
  pending: boolean;
  header: ReactElement;
}

const albumOfCell = (cell: Cell): MusicAlbum | null => (cell.kind === "album" ? cell.album : null);
// La grille EST la page : sa vue n'a pas à se mesurer, seuls ses gestes comptent.
const gesturesOf = ({ ref: _ref, ...gestures }: ReturnType<typeof useShelfWarmup<Cell>>) => gestures;

export const SearchKindList = memo(function SearchKindList({ page, query, filter, library, external, albumOwnership, pending, header }: SearchKindListProps) {
  const { t } = useTranslation("music");
  const player = usePagesPlayer();
  const current = usePagesCurrentKey();
  const { pad } = useKitSize();
  const width = useContentWidth();
  const layout = useMemo(() => layoutSearch(library, external ? { ...external, top: null } : null), [library, external]);
  const cells = useMemo<Cell[]>(() => {
    if (filter === "tracks") return layout.tracks.map((track, index) => ({ kind: "track", key: track.key, track, index }));
    if (filter === "albums") return layout.albums.map((album) => ({ kind: "album", key: album.key, album }));
    if (filter === "artists") return layout.artists.map((artist) => ({ kind: "artist", key: artist.key, artist }));
    return [
      ...layout.libraryPlaylists.map((playlist) => ({ kind: "playlist" as const, key: playlist.jellyfinId, playlist })),
      ...layout.externalPlaylists.map((playlist) => ({ kind: "external" as const, key: playlist.key, playlist })),
    ];
  }, [filter, layout]);
  const contextId = `search:${query}:tracks`;
  usePlayabilityProbe(useOctavePagesProvider(), layout.tracks);
  const play = useCallback((index: number) => playRow(player, layout.tracks, index, contextId), [contextId, layout.tracks, player]);
  const grid = layoutGrid(width, pad, { columns: filter === "tracks" ? 1 : 2, min: 164, gap: pad ? 18 : 14, rowGap: pad ? 24 : 20 });
  const columns = filter === "tracks" ? 1 : grid.columns;
  const card = (cell: Cell) => {
    if (cell.kind === "album") return <AlbumCard album={cell.album} ownership={searchAlbumOwnership(cell.album, albumOwnership)} width={grid.cell} />;
    if (cell.kind === "artist") return <ArtistCard artist={cell.artist} width={grid.cell} />;
    if (cell.kind === "playlist") return <PlaylistCard playlist={cell.playlist} width={grid.cell} />;
    return cell.kind === "external" ? <ExternalPlaylistCard playlist={cell.playlist} width={grid.cell} /> : null;
  };
  const warmup = useShelfWarmup<Cell>(filter === "albums" ? albumOfCell : undefined, true);
  return (
    <MusicList
      page={page} root key={`${filter}:${columns}`} {...gesturesOf(warmup)} data={cells} keyExtractor={(cell) => cell.key} numColumns={columns} columnWrapperStyle={columns > 1 ? { gap: grid.gap } : undefined}
      renderItem={({ item }) => (item.kind === "track"
        ? <TrackRow track={item.track} index={item.index} list={layout.tracks} contextId={contextId} playing={current === item.track.key} onPlay={play} />
        : <View style={{ width: grid.cell, marginBottom: grid.rowGap }}>{card(item)}</View>)}
      ListHeaderComponent={header} ListFooterComponent={pending ? <TrackRowsSkeleton count={6} /> : null}
      ListEmptyComponent={pending ? null : <EmptyState icon="magnifying_glass_minus-regular" title={t("search.kindEmpty", { query })} />}
      maxToRenderPerBatch={10} windowSize={7}
    />
  );
});
