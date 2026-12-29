/**
 * Octave mobile — un ALBUM : pochette, artistes, année, nombre de titres et durée, puis ses titres disque par disque, sa date et son
 * label au dos. Un album d'ailleurs que la bibliothèque a EN ENTIER ouvre la vue de la bibliothèque ; en partie, ses titres présents
 * sont les siens (`libraryAlbumOf`). Ouvert depuis une carte, sa tête est là aussitôt.
 */
import { useCallback, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { openPlaylistChooserForMany } from "@tentacle-tv/api-client";
import { longReleaseDate } from "@tentacle-tv/shared/octave";
import { entityTarget } from "@tentacle-tv/shared/octave/mode";
import { Title, ToggleButton, Txt } from "@/kit";
import { PageHead, type HeadAction, type MenuItem } from "@/kit/shell";
import { useFavoriteGesture } from "../../collections/useFavoriteGesture";
import { useOctavePageScroll } from "../../layout/useOctavePageScroll";
import { KeepCollectionButton } from "../../offline/KeepCollectionButton";
import { OfflinePageFallback } from "../../offline/OfflinePageFallback";
import { useOfflinePage } from "../../offline/useOfflinePage";
import { ImportedAlbumMeta } from "../../releases/ImportedAlbumMeta";
import { useOctaveNav } from "../env/nav";
import { ownedCount } from "../env/owned";
import { usePagesCurrentKey, usePagesPlayer } from "../env/pagesPlayer";
import { playFrom, playRow } from "../env/playFrom";
import { useMobileTrackActions } from "../env/useMobileActionsUi";
import { MobileSelectionBar } from "../selection/MobileSelectionBar";
import { SelectableTrackRow } from "../selection/SelectableTrackRow";
import { SELECTION_BAR_ROOM, useTrackSelection } from "../selection/useTrackSelection";
import { MusicList, MusicPage } from "../ui/MusicPage";
import { TrackRow } from "../ui/TrackRow";
import { useCoverFace } from "../ui/useCoverFace";
import { TrackRowsSkeleton } from "../ui/ViewStates";
import { AlbumNotes } from "./AlbumNotes";
import { CollectionHead, HeadArtwork, MetaLine } from "./CollectionHead";
import { HeadWaiting } from "./HeadWaiting";
import { PageProblem } from "./PageProblem";
import { HEAD_FROM } from "./TrackCollectionPage";
import { useAlbumPage } from "./useAlbumPage";
import { useCountAndDuration } from "./useCountAndDuration";

const HIDE = { album: true } as const;

export function OctaveAlbumScreen({ id }: { id: string }) {
  const { t, i18n } = useTranslation("music");
  const player = usePagesPlayer();
  const current = usePagesCurrentKey();
  const nav = useOctaveNav();
  const scroll = useOctavePageScroll();
  const { album, data, tracks, rows, preview } = useAlbumPage(id);
  const { canAddToPlaylist } = useMobileTrackActions();
  const contextId = `album:${id}`;
  const face = useCoverFace(data?.key ?? null, data?.artworkUrl);
  const like = useFavoriteGesture(useMemo(() => (data && !preview ? { section: "albums" as const, item: data } : null), [data, preview]));
  const meta = useCountAndDuration(data?.trackCount ?? tracks.length, data?.durationMs ?? tracks.reduce((sum, track) => sum + (track.durationMs ?? 0), 0));
  const play = useCallback((index: number) => playRow(player, tracks, index, contextId), [contextId, player, tracks]);
  // « Sélectionner » : cocher des titres, puis les gestes groupés (modèle partagé, le même que le bureau).
  const selection = useTrackSelection(useMemo(() => tracks.map((track) => track.key), [tracks]));
  const chosen = useMemo(() => tracks.filter((track) => selection.selected.has(track.key)), [selection.selected, tracks]);
  const page = useOfflinePage(album, [`album:${id}`, `album:jf:${id}`]);

  if (page.view === "kept" || page.view === "offlineMissing") return <OfflinePageFallback keptKey={page.keptKey} />;
  if (page.view === "error") return <PageProblem message={t("album.notFound")} onRetry={() => void album.refetch()} />;

  const byline = data?.artists.map((artist) => artist.name).join(", ") ?? "";
  const artist = data?.artists.map(entityTarget).find((target) => target !== null) ?? null;
  const owned = data?.jellyfinId === null ? ownedCount(tracks) : 0;
  const year = data ? (data.year != null ? String(data.year) : (data.releaseDate?.slice(0, 4) ?? null)) : null;
  const addable = tracks.filter(canAddToPlaylist);
  const more: MenuItem[] = !data || preview ? [] : [
    ...(tracks.length > 1 ? [{ key: "select", icon: "check_circle-regular" as const, title: t("selection.start"), onPress: selection.start }] : []),
    ...(addable.length > 0 ? [{ key: "add", icon: "playlist-regular" as const, title: t("selection.addAll"), onPress: () => openPlaylistChooserForMany(addable) }] : []),
    ...(artist ? [{ key: "artist", icon: "user-regular" as const, title: t("track.goToArtist"), onPress: () => nav.artistTarget(artist) }] : []),
  ];
  const actions: HeadAction[] | undefined = selection.selecting ? [{ key: "done", icon: "check-bold", label: t("selection.done"), onPress: selection.clear }] : undefined;

  const header = (
    <>
      {data ? (
        <CollectionHead
          title={data.title} art={(size) => <HeadArtwork url={data.artworkUrl} size={size} />} scrollY={scroll.scrollY} canPlay={tracks.length > 0}
          onPlay={() => playFrom(player, tracks, 0, contextId)} onShuffle={() => player?.playShuffled(tracks, contextId)}
          meta={
            <>
              {byline ? <Txt kind="strong" tone="key" lines={2} accessibilityRole={artist ? "link" : undefined} onPress={artist ? () => nav.artistTarget(artist) : undefined}>{byline}</Txt> : null}
              <MetaLine parts={[data.kind === "album" ? null : t(`album.kind.${data.kind}`), year, !preview && meta, owned > 0 && !preview && t("availability.albumCoverage", { count: owned, total: tracks.length })]} />
              {data.imported ? <ImportedAlbumMeta sourceUrl={data.sourceUrl ?? null} /> : null}
            </>
          }
        >
          {preview ? null : <KeepCollectionButton kind="album" collectionKey={data.key} title={data.title} subtitle={byline || null} tracks={tracks} />}
          {like ? <ToggleButton icon="heart" on={like.on} label={like.label} onChange={like.toggle} /> : null}
        </CollectionHead>
      ) : <HeadWaiting />}
      {preview ? <TrackRowsSkeleton count={Math.min(12, data?.trackCount ?? 8)} /> : null}
    </>
  );
  const date = data ? longReleaseDate(data.releaseDate ?? null, i18n.language) : null;
  const footer = data && !preview ? (
    <>
      {date || data.label ? (
        <View style={st.back}>
          {date ? <Txt kind="note" tone="ink3">{t("views.released", { date })}</Txt> : null}
          {data.label ? <Txt kind="note" tone="ink3">℗ {data.label}</Txt> : null}
        </View>
      ) : null}
      <AlbumNotes album={data} />
    </>
  ) : null;

  return (
    <MusicPage face={face}>
      <MusicList
        page={scroll} extraBottom={selection.selecting ? SELECTION_BAR_ROOM : 0} data={preview ? [] : rows} extraData={selection.selecting ? selection.selected : null}
        keyExtractor={(row) => (row.kind === "disc" ? `disc:${row.disc}` : row.track.key)} ListHeaderComponent={header} ListFooterComponent={footer}
        renderItem={({ item }) => {
          if (item.kind === "disc") return <Title size="item" style={st.disc}>{t("album.disc", { number: item.disc })}</Title>;
          const row = { track: item.track, index: item.index, list: tracks, contextId, numbered: true, byline, hide: HIDE };
          return selection.selecting
            ? <SelectableTrackRow {...row} rowKey={item.track.key} selected={selection.selected.has(item.track.key)} onToggle={selection.toggle} />
            : <TrackRow {...row} playing={current === item.track.key} onPlay={play} />;
        }}
      />
      <PageHead title={data?.title ?? ""} scrollY={scroll.scrollY} from={HEAD_FROM} actions={actions} more={selection.selecting ? undefined : more} />
      {selection.selecting ? <MobileSelectionBar count={chosen.length} total={tracks.length} tracks={chosen} onSelectAll={selection.selectAll} onDone={selection.clear} /> : null}
    </MusicPage>
  );
}

const st = StyleSheet.create({
  disc: { marginTop: 18, marginBottom: 8 },
  back: { marginTop: 20, gap: 3 },
});
