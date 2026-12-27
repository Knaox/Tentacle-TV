/**
 * Octave mobile — une PLAYLIST : sa tête (jaquette, nom, à qui elle est, nombre de titres et durée), Lecture, Aléatoire, garder, et
 * « ⋯ » : sa feuille (enrichir, importer, l'ajouter ailleurs, renommer, partager, membres, dupliquer, supprimer ou quitter). Puis ses
 * titres : chercher, filtrer, trier, et les ranger avec le crayon de l'en-tête. L'ordre glissé devient celui de la playlist ; tout
 * se voit en direct sur les autres appareils du compte.
 */
import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { openPlaylistChooserForMany, useImportInto, useMusicShelvesCapability } from "@tentacle-tv/api-client";
import { libraryPlaylistKey } from "@tentacle-tv/offline-core/music";
import { playlistCoverUrls } from "@tentacle-tv/shared/music";
import { enrichListRows } from "@tentacle-tv/shared/octave";
import { Button, RoundButton, Txt } from "@/kit";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openCollectionSheet, type CollectionSheetExtra } from "../../collections/collectionSheetStore";
import { hasCollectionActions } from "../../collections/collectionEligibility";
import { KeepCollectionButton } from "../../offline/KeepCollectionButton";
import { OfflinePageFallback } from "../../offline/OfflinePageFallback";
import { useOfflinePage } from "../../offline/useOfflinePage";
import { CollectionHead, HEAD_RADIUS, MetaLine } from "../../pages/entity/CollectionHead";
import { HeadWaiting } from "../../pages/entity/HeadWaiting";
import { PageProblem } from "../../pages/entity/PageProblem";
import { useCountAndDuration } from "../../pages/entity/useCountAndDuration";
import { useOctaveNav } from "../../pages/env/nav";
import { useOctavePagesProvider } from "../../pages/env/pagesEnv";
import { usePagesPlayer } from "../../pages/env/pagesPlayer";
import { markSuggested, playFrom } from "../../pages/env/playFrom";
import { useMobileTrackActions } from "../../pages/env/useMobileActionsUi";
import { LibraryPlaylistArtwork } from "../../pages/ui/PlaylistArtwork";
import { useCoverFace } from "../../pages/ui/useCoverFace";
import { EmptyState } from "../../pages/ui/ViewStates";
import { usePlaylistData } from "../data/useListData";
import { EnrichBar } from "../enrich/EnrichBar";
import { usePlaylistEnrich } from "../enrich/usePlaylistEnrich";
import { SharedLine } from "../members/SharedLine";
import { openPlaylistSheet } from "../sheets/playlistSheetStore";
import { useMobilePlaylistRemoval } from "../sheets/useMobilePlaylistManage";
import { PlaylistSuggestionsSection } from "../suggestions/PlaylistSuggestionsSection";
import { usePlaySuggestion } from "../suggestions/usePlaylistSuggestions";
import { ListPage } from "./ListPage";

export function OctavePlaylistScreen({ id }: { id: string }) {
  const { t } = useTranslation("music");
  const { t: ti } = useTranslation("musicImport");
  const player = usePagesPlayer();
  const nav = useOctaveNav();
  const { playlist, natural, order, rules, loading } = usePlaylistData(id);
  const { data } = playlist;
  // Modifier, gérer : le serveur seul le sait faire. Hors ligne, la playlist se lit.
  const offline = useOfflineMode();
  const canAdd = rules.canAdd && !offline;
  const remove = useMobilePlaylistRemoval(useMemo(() => (data ? { jellyfinId: id, name: data.name } : null), [data, id]));
  const onRemove = useCallback((rowKeys: readonly string[]) => void remove(natural, new Set(rowKeys)), [natural, remove]);
  const allTracks = useMemo(() => natural.map((row) => row.track), [natural]);
  const contextId = `playlist:${id}`;
  const page = useOfflinePage(playlist, [libraryPlaylistKey(id)]);
  const intoPaths = useImportInto(useOctavePagesProvider());
  const { canAddToPlaylist } = useMobileTrackActions();
  const shelves = useMusicShelvesCapability();
  const meta = useCountAndDuration(natural.length, natural.reduce((sum, row) => sum + (row.track.durationMs ?? 0), 0));
  const face = useCoverFace(data ? id : null, data ? playlistCoverUrls(data)[0] : null);
  // « Enrichir » : des suggestions intercalées, jamais écrites dans la playlist.
  const { enrich, shown, suggestionActions, keptTracks } = usePlaylistEnrich(id, data, allTracks, canAdd, offline);
  // « Lecture » et « Aléatoire » jouent ce qu'on voit : l'ordre affiché, suggestions comprises et marquées dans la file.
  const listed = useMemo(() => {
    const rows = shown ? enrichListRows(order.rows, enrich.suggestions) : order.rows;
    const tracks = rows.map((row) => row.track);
    return { tracks, marked: markSuggested(tracks, new Set(rows.flatMap((row) => (row.suggestion ? [row.track.key] : [])))) };
  }, [enrich.suggestions, order.rows, shown]);
  const playSuggestion = usePlaySuggestion(id, listed.tracks);

  if (page.view === "kept" || page.view === "offlineMissing") return <OfflinePageFallback keptKey={page.keptKey} />;
  if (page.view === "error") return <PageProblem message={t("playlist.notFound")} onRetry={() => void playlist.refetch()} />;

  const importInto = data && canAdd && (intoPaths.albumAvailable || intoPaths.filesAvailable) ? () => openPlaylistSheet({ kind: "import", into: { playlistId: id, name: data.name } }) : null;
  const addable = allTracks.filter(canAddToPlaylist);
  const extra: CollectionSheetExtra[] = [
    ...(shown ? [{ key: "enrich", icon: "sparkle-regular" as const, title: t("suggestions.enrich.label"), on: enrich.enabled, disabled: enrich.busy, onPress: () => void enrich.setEnabled(!enrich.enabled) }] : []),
    ...(importInto && data ? [{ key: "import", icon: "arrow_square_in-regular" as const, title: ti("entryShort"), onPress: importInto }] : []),
    // Tous ses titres, dans l'ordre, dans une AUTRE playlist (doublons : au choix).
    ...(addable.length > 0 ? [{ key: "add", icon: "playlist-regular" as const, title: t("selection.addAll"), onPress: () => openPlaylistChooserForMany(addable) }] : []),
  ];
  const subject = data ? { section: "playlists" as const, item: { kind: "library" as const, playlist: data } } : null;
  const managed = subject !== null && !offline && (extra.length > 0 || hasCollectionActions(subject, shelves));

  return (
    <ListPage
      title={data?.name ?? ""} contextId={contextId} face={face} natural={natural} order={order} loading={loading}
      // Partagée : retirer suit le droit du compte (le serveur le tient).
      onRemove={rules.canRemove && !offline ? onRemove : undefined}
      suggestions={shown ? enrich.suggestions : undefined} suggestionActions={suggestionActions}
      head={({ scrollY }) => (data ? (
        <>
          <CollectionHead
            title={data.name} art={(size) => <LibraryPlaylistArtwork playlist={data} size={size} radius={HEAD_RADIUS} />} scrollY={scrollY}
            meta={<>{loading ? null : <MetaLine parts={[meta]} />}<SharedLine playlist={data} />{data.description ? <Txt kind="note" tone="ink2">{data.description}</Txt> : null}</>}
            canPlay={listed.tracks.length > 0} onPlay={() => playFrom(player, listed.marked, 0, contextId)} onShuffle={() => player?.playShuffled(listed.marked, contextId)}
          >
            {loading ? null : <KeepCollectionButton kind="playlist" collectionKey={`jf:${id}`} title={data.name} tracks={keptTracks} />}
            {managed ? <RoundButton icon="dots_three-bold" label={t("playlistManage.more", { name: data.name })} onPress={() => openCollectionSheet({ subject, extra })} /> : null}
          </CollectionHead>
          {shown ? <EnrichBar enrich={enrich} /> : null}
        </>
      ) : <HeadWaiting />)}
      empty={
        <EmptyState
          icon="playlist-regular" title={t("playlist.empty")} hint={rules.canAdd ? t("views.playlistEmptyHint") : undefined}
          action={
            <>
              <Button kind="action" icon="magnifying_glass-regular" onPress={() => nav.search()}>{t("views.findMusic")}</Button>
              {importInto ? <Button icon="arrow_square_in-regular" onPress={importInto}>{ti("entryShort")}</Button> : null}
            </>
          }
        />
      }
      footer={({ scrollY }) => <PlaylistSuggestionsSection playlistId={id} tracks={allTracks} scrollY={scrollY} onPlay={playSuggestion} />}
    />
  );
}
