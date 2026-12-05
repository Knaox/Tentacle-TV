/**
 * Octave mobile — une PLAYLIST, comme le bureau : sa tête (pochette, nom, description, nombre de titres et
 * durée, Lecture, Aléatoire), puis ses titres — chercher, filtrer, trier, et, en mode « Modifier » seulement,
 * glisser un titre à sa place par sa poignée (l'ordre glissé devient celui de la playlist Jellyfin ; les attentes gardent la leur dans la
 * préférence du compte). Une playlist modifiable a « Modifier » (le « – » de chaque titre, avec « Annuler »
 * dans l'avis), le cœur (favori) et « ⋯ » : la feuille d'actions partagée (favori, renommer, dupliquer,
 * partager, supprimer ou quitter). Tout se voit en direct sur les autres
 * appareils du compte (`music:playlist`, `music:listPrefs`).
 */

import { useCallback, useMemo } from "react";
import { Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Import, ListMusic, MoreHorizontal, Search } from "lucide-react-native";
import { useImportInto } from "@tentacle-tv/api-client";
import { enrichListRows, markPlayerSuggested, queueActions, type ListRow } from "@tentacle-tv/shared/octave";
import { typography, useTheme } from "@/theme";
import { useOctavePagesProvider, usePagesPlayer } from "../../pages";
import { playFrom } from "../../pages/env/playFrom";
import { libraryPlaylistKey } from "@tentacle-tv/offline-core/music";
import { KeepCollectionButton } from "../../offline/KeepCollectionButton";
import { OfflinePageFallback } from "../../offline/OfflinePageFallback";
import { useOfflinePage } from "../../offline/useOfflinePage";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useOctaveNav } from "../../pages/env/nav";
import { LibraryPlaylistArtwork } from "../../pages/ui/PlaylistArtwork";
import { CollectionHeader, MetaLine } from "../../pages/entity/CollectionHeader";
import { useCountAndDuration } from "../../pages/entity/useCountAndDuration";
import { EmptyState, ErrorState, PillButton } from "../../pages/ui/ViewStates";
import { usePageMetrics } from "../../pages/ui/pageStyle";
import { usePlaylistData } from "../data/useListData";
import { openPlaylistSheet } from "../sheets/playlistSheetStore";
import { useMobilePlaylistRemoval } from "../sheets/useMobilePlaylistManage";
import { GlassIconButton } from "./BarButtons";
import { AddAllButton } from "../../pages/selection/AddAllButton";
import { ListPage } from "./ListPage";
import { SharedLine } from "../members/SharedLine";
import { CollectionFavoriteButton } from "../../collections/CollectionFavoriteButton";
import { useCollectionLongPress } from "../../collections/useCollectionLongPress";
import { EnrichBar } from "../enrich/EnrichBar";
import { EnrichToggle } from "../enrich/EnrichToggle";
import { usePlaylistEnrich } from "../enrich/usePlaylistEnrich";
import { PlaylistSuggestionsSection } from "../suggestions/PlaylistSuggestionsSection";
import { usePlaylistSuggestionGestures } from "../suggestions/usePlaylistSuggestions";

export function OctavePlaylistScreen({ id }: { id: string }) {
  const { t } = useTranslation("music");
  const { t: ti } = useTranslation("musicImport");
  const theme = useTheme();
  const player = usePagesPlayer();
  const nav = useOctaveNav();
  const { gutter } = usePageMetrics();
  const { playlist, natural, order, rules, loading } = usePlaylistData(id);
  const data = playlist.data;
  const target = useMemo(() => (data ? { jellyfinId: id, name: data.name } : null), [data, id]);
  const removeRows = useMobilePlaylistRemoval(target);
  const onRemove = useCallback((row: ListRow) => void removeRows(natural, new Set([row.rowKey])), [natural, removeRows]);
  const onRemoveRows = useCallback((rowKeys: readonly string[]) => void removeRows(natural, new Set(rowKeys)), [natural, removeRows]);
  const tracks = useMemo(() => order.rows.map((r) => r.track), [order.rows]);
  const allTracks = useMemo(() => natural.map((r) => r.track), [natural]);
  const contextId = `playlist:${id}`;
  const page = useOfflinePage(playlist, [libraryPlaylistKey(id)]);
  // Modifier, gérer : le serveur seul le sait faire — hors ligne, la playlist se lit, elle ne se modifie pas.
  const offline = useOfflineMode();
  // Partagée : retirer suit le droit du compte (le serveur le tient) ; un membre a « ⋯ » pour voir et quitter.
  const canRemove = rules.canRemove && !offline;
  // Un album, des fichiers du téléphone : à la fin de CETTE playlist (si le compte peut y ajouter).
  const intoPaths = useImportInto(useOctavePagesProvider());
  const subject = useMemo(() => (data ? { section: "playlists" as const, item: { kind: "library" as const, playlist: data } } : null), [data]);
  const sheet = useCollectionLongPress(subject);
  const meta = useCountAndDuration(natural.length, natural.reduce((s, r) => s + (r.track.durationMs ?? 0), 0));
  // « Enrichir » (M-18) : des suggestions intercalées, jamais écrites dans la playlist ; gardées seulement `keepOffline`.
  const enriched = usePlaylistEnrich(id, data, allTracks, rules.canAdd && !offline, offline);
  // « Lecture » et « Aléatoire » jouent ce qu'on voit : suggestions comprises, marquées dans la file.
  const shownRows = useMemo(() => (enriched.shown ? enrichListRows(order.rows, enriched.enrich.suggestions) : order.rows), [enriched.enrich.suggestions, enriched.shown, order.rows]);
  const shownTracks = useMemo(() => shownRows.map((r) => r.track), [shownRows]);
  const suggestedKeys = useMemo(() => new Set(shownRows.flatMap((r) => (r.suggestion ? [r.track.key] : []))), [shownRows]);
  // « Suggestions pour la suite » (S1205) : à part, sous les titres ; elles partent au bout de la file de chaque lancement.
  const next = usePlaylistSuggestionGestures(id, shownTracks);

  // Hors ligne, la page gardée (son dernier affichage en ligne) se montre ; sans elle, la playlist gardée sur l'appareil.
  if (page.view === "kept" || page.view === "offlineMissing") return <OfflinePageFallback keptKey={page.keptKey} />;
  if (page.view === "error") return <ErrorState onRetry={() => void playlist.refetch()} message={t("playlist.notFound")} />;

  const hero = (scrollY: Parameters<typeof CollectionHeader>[0]["scrollY"]) => (
    <>
      <CollectionHeader
        kicker={t("playlist.kicker")}
        title={data?.name ?? ""}
        artworkUrl={data?.artworkUrl ?? null}
        renderArt={data ? (size) => <LibraryPlaylistArtwork playlist={data} size={size} radius={14} /> : undefined}
        scrollY={scrollY}
        meta={
          <>
            <MetaLine parts={[loading ? null : meta]} />
            {data ? <SharedLine playlist={data} /> : null}
          </>
        }
        canPlay={tracks.length > 0}
        // La lecture suit l'ordre AFFICHÉ (trié, cherché) : « Lecture » joue ce qu'on voit.
        onPlay={() => {
          playFrom(player, shownTracks, 0, contextId, next.shape);
          if (player) markPlayerSuggested(player, contextId, suggestedKeys);
        }}
        onShuffle={() => {
          if (!player) return;
          queueActions.playShuffled(player, shownTracks, contextId, next.shape);
          markPlayerSuggested(player, contextId, suggestedKeys);
        }}
        // Garder la playlist ENTIÈRE sur l'appareil (et la tenir à jour), comme le bureau.
        extra={
          data && !loading ? (
            <>
              <KeepCollectionButton kind="playlist" collectionKey={`jf:${id}`} title={data.name} tracks={enriched.keptTracks} />
              {enriched.shown ? <EnrichToggle enrich={enriched.enrich} /> : null}
              {/* Tous ses titres, dans l'ordre, dans une AUTRE playlist (doublons : au choix). */}
              <AddAllButton tracks={allTracks} />
            </>
          ) : undefined
        }
      />
      {data?.description ? <Text style={[typography.caption, { color: theme.colors.text.secondary, paddingHorizontal: gutter, paddingBottom: 8, textAlign: "center" }]}>{data.description}</Text> : null}
      {enriched.shown ? <EnrichBar enrich={enriched.enrich} gutter={gutter} /> : null}
    </>
  );

  const importInto =
    data && !offline && rules.canAdd && (intoPaths.albumAvailable || intoPaths.filesAvailable)
      ? () => openPlaylistSheet({ kind: "import", into: { playlistId: id, name: data.name } })
      : null;

  const empty = (
    <EmptyState
      icon={ListMusic}
      title={t("playlist.empty")}
      hint={rules.canAdd ? t("views.playlistEmptyHint") : undefined}
      action={
        <View style={{ alignItems: "center", gap: 8 }}>
          <PillButton label={t("views.findMusic")} icon={Search} onPress={() => nav.search()} />
          {importInto ? <PillButton label={ti("entryShort")} icon={Import} onPress={importInto} /> : null}
        </View>
      }
    />
  );

  // « Importer » (un album, des fichiers), le cœur, puis « ⋯ » : la feuille d'actions partagée (favori, modifier,
  // partager, supprimer ou quitter).
  const actions = data ? (
    <>
      {importInto ? <GlassIconButton icon={Import} label={ti("intoTitle", { name: data.name })} onPress={importInto} /> : null}
      <CollectionFavoriteButton subject={subject!} />
      {!offline && sheet ? <GlassIconButton icon={MoreHorizontal} label={t("playlistManage.more", { name: data.name })} onPress={sheet} /> : null}
    </>
  ) : null;

  return (
    <ListPage
      title={data?.name ?? ""}
      contextId={contextId}
      hero={hero}
      natural={natural}
      order={order}
      loading={loading}
      empty={empty}
      onRemove={canRemove ? onRemove : undefined}
      onRemoveRows={canRemove ? onRemoveRows : undefined}
      actions={actions}
      suggestions={enriched.shown ? enriched.enrich.suggestions : undefined}
      suggestionActions={enriched.suggestionActions}
      shape={next.shape}
      footer={(scrollY) => <PlaylistSuggestionsSection playlistId={id} tracks={allTracks} scrollY={scrollY} gutter={gutter} onPlay={next.playSuggestion} />}
    />
  );
}
