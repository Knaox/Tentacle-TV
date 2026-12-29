/**
 * Octave mobile — une PLAYLIST : sa tête (jaquette, nom, à qui elle est, nombre de titres et durée), Lecture, Aléatoire, garder, et
 * « ⋯ » : sa feuille (enrichir, importer, l'ajouter ailleurs, renommer, partager, membres, dupliquer, supprimer ou quitter). Puis ses
 * titres : chercher, filtrer, trier, et les ranger avec le crayon de l'en-tête. L'ordre glissé devient celui de la playlist ; tout
 * se voit en direct sur les autres appareils du compte.
 */
import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useImportInto } from "@tentacle-tv/api-client";
import { Button, RoundButton, Txt } from "@/kit";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openCollectionSheet, type CollectionSheetExtra } from "../../collections/collectionSheetStore";
import { coverOf, subjectHasMenu } from "../../collections/collectionSubject";
import { openPlaylistChooser } from "../../gestures/chooserStore";
import { useTrackGestures } from "../../gestures/useTrackGestures";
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
import { LibraryPlaylistArtwork } from "../../pages/ui/PlaylistArtwork";
import { useCoverFace } from "../../pages/ui/useCoverFace";
import { EmptyState } from "../../pages/ui/ViewStates";
import { useListPage } from "../data/useListPage";
import { EnrichBar } from "../enrich/EnrichBar";
import { usePlaylistEnrich } from "../enrich/usePlaylistEnrich";
import { SharedLine } from "../members/SharedLine";
import { playlistFacts } from "../playlistFacts";
import { openPlaylistSheet } from "../sheets/playlistSheetStore";
import { usePlaylistRemoval } from "../sheets/useMobilePlaylistManage";
import { PlaylistSuggestionsSection } from "../suggestions/PlaylistSuggestionsSection";
import { usePlaySuggestion } from "../suggestions/usePlaylistSuggestions";
import { ListPage } from "./ListPage";

export function OctavePlaylistScreen({ id }: { id: string }) {
  const { t } = useTranslation("music");
  const { t: ti } = useTranslation("musicImport");
  const player = usePagesPlayer();
  const nav = useOctaveNav();
  const contextId = `playlist:${id}`;
  const list = useListPage(contextId);
  const { page: view, playlist: data, rows, tracks, status } = list;
  const rights = playlistFacts(data);
  // Modifier, gérer : le serveur seul le sait faire. Hors ligne, la playlist se lit.
  const offline = useOfflineMode();
  const canAdd = rights.canAdd && !offline;
  const remove = usePlaylistRemoval(id, data?.name ?? null);
  const onRemove = useCallback((rowKeys: readonly string[]) => remove(rows, new Set(rowKeys)), [remove, rows]);
  const page = useOfflinePage({ data, isPending: status === "loading", isError: status === "refused" }, [`playlist:jf:${id}`]);
  const intoPaths = useImportInto(useOctavePagesProvider());
  const { canAddToPlaylist } = useTrackGestures();
  const meta = useCountAndDuration(view?.total ?? 0, view?.durationMs ?? 0);
  const face = useCoverFace(data ? id : null, data ? coverOf(data) : null);
  // « Enrichir » : des suggestions intercalées, jamais écrites dans la playlist.
  const enrich = usePlaylistEnrich(id, data, view?.enrich ?? null, canAdd, offline);
  // « Lecture » et « Aléatoire » jouent ce qu'on voit : l'ordre affiché, suggestions comprises et marquées dans la file.
  const listed = useMemo(() => {
    const shown = rows.map((row) => row.track);
    return { tracks: shown, marked: markSuggested(shown, new Set(rows.flatMap((row) => (row.suggestion ? [row.track.key] : [])))) };
  }, [rows]);
  const playSuggestion = usePlaySuggestion(id, listed.tracks);

  if (page.view === "kept" || page.view === "offlineMissing") return <OfflinePageFallback keptKey={page.keptKey} />;
  if (page.view === "error") return <PageProblem message={t("playlist.notFound")} onRetry={() => void list.reload()} />;

  const importInto = data && canAdd && (intoPaths.albumAvailable || intoPaths.filesAvailable) ? () => openPlaylistSheet({ kind: "import", into: { playlistId: id, name: data.name } }) : null;
  const addable = tracks.filter(canAddToPlaylist);
  const { state } = enrich;
  const extra: CollectionSheetExtra[] = [
    ...(state ? [{ key: "enrich", icon: "sparkle-regular" as const, title: t("suggestions.enrich.label"), on: state.enabled, disabled: enrich.busy, onPress: () => enrich.setEnabled(!state.enabled) }] : []),
    ...(importInto ? [{ key: "import", icon: "arrow_square_in-regular" as const, title: ti("entryShort"), onPress: importInto }] : []),
    // Tous ses titres, dans l'ordre, dans une AUTRE playlist (doublons : au choix).
    ...(addable.length > 0 ? [{ key: "add", icon: "playlist-regular" as const, title: t("selection.addAll"), onPress: () => openPlaylistChooser(addable) }] : []),
  ];
  const subject = data ? { section: "playlists" as const, item: { kind: "library" as const, playlist: data } } : null;
  const managed = subject !== null && !offline && (extra.length > 0 || subjectHasMenu(subject));

  return (
    <ListPage
      title={data?.name ?? ""} contextId={contextId} face={face} list={list}
      // Partagée : retirer suit le droit du compte (le serveur le tient).
      onRemove={rights.canRemove && !offline ? onRemove : undefined} suggestionActions={enrich.suggestionActions}
      head={({ scrollY }) => (data ? (
        <>
          <CollectionHead
            title={data.name} art={(size) => <LibraryPlaylistArtwork playlist={data} size={size} radius={HEAD_RADIUS} />} scrollY={scrollY}
            meta={<><MetaLine parts={[meta]} /><SharedLine playlist={data} />{data.description ? <Txt kind="note" tone="ink2">{data.description}</Txt> : null}</>}
            canPlay={listed.tracks.length > 0} onPlay={() => playFrom(player, listed.marked, 0, contextId)} onShuffle={() => player?.playShuffled(listed.marked, contextId)}
          >
            <KeepCollectionButton kind="playlist" collectionKey={`jf:${id}`} title={data.name} tracks={list.kept} />
            {managed ? <RoundButton icon="dots_three-bold" label={t("playlistManage.more", { name: data.name })} onPress={() => openCollectionSheet({ subject, extra })} /> : null}
          </CollectionHead>
          {state ? <EnrichBar state={state} busy={enrich.busy} failed={enrich.failed} onRefresh={enrich.refresh} /> : null}
        </>
      ) : <HeadWaiting />)}
      empty={
        <EmptyState
          icon="playlist-regular" title={t("playlist.empty")} hint={rights.canAdd ? t("views.playlistEmptyHint") : undefined}
          action={
            <>
              <Button kind="action" icon="magnifying_glass-regular" onPress={() => nav.search()}>{t("views.findMusic")}</Button>
              {importInto ? <Button icon="arrow_square_in-regular" onPress={importInto}>{ti("entryShort")}</Button> : null}
            </>
          }
        />
      }
      footer={({ scrollY }) => <PlaylistSuggestionsSection playlistId={id} tracks={tracks} scrollY={scrollY} onPlay={playSuggestion} />}
    />
  );
}
