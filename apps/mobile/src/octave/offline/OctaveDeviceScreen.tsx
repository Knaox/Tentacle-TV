/**
 * Octave (mobile) — « SUR CET APPAREIL » : la musique gardée, lisible sans réseau. Combien, quelle place, ce qui arrive, le mode hors
 * ligne et la tenue à jour ; puis les playlists et les albums, et tous les titres. Une collection s'ouvre comme une page EMPILÉE
 * (`?c=`) ; une playlist dont la page est gardée s'ouvre SUR SA PAGE (`keptCollectionRoute`). C'est aussi l'accueil d'Octave hors
 * ligne (`asHome`).
 */
import { useCallback, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter, type Href } from "expo-router";
import { useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { musicKeys, useLibraryPlaylistOrder } from "@tentacle-tv/api-client";
import { deviceModel, keptBytes, keptCollectionCover, orderDeviceCollections, type DeviceCollection } from "@tentacle-tv/offline-core/music";
import { GiantTitle, Title, Txt } from "@/kit";
import { PageHead } from "@/kit/shell";
import { offlineDiskInfo } from "@/offline/engineApi";
import { formatBytes } from "@/offline/formatBytes";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useOctavePageScroll } from "../layout/useOctavePageScroll";
import { CollectionHead, HEAD_RADIUS, MetaLine } from "../pages/entity/CollectionHead";
import { HEAD_FROM } from "../pages/entity/TrackCollectionPage";
import { useCountAndDuration } from "../pages/entity/useCountAndDuration";
import { usePagesCurrentKey, usePagesPlayer } from "../pages/env/pagesPlayer";
import { MusicHead } from "../pages/ui/MusicHead";
import { MusicList, MusicPage } from "../pages/ui/MusicPage";
import { PlaylistArtwork } from "../pages/ui/PlaylistArtwork";
import { Shelf } from "../pages/ui/Shelf";
import { TrackRow } from "../pages/ui/TrackRow";
import { useCoverFace } from "../pages/ui/useCoverFace";
import { EmptyState } from "../pages/ui/ViewStates";
import type { OctaveScreenProps } from "../registry/octaveRegistryTypes";
import { useOctaveStacked } from "../shell/useOctaveTab";
import { DeviceCollectionCard } from "./DeviceCollectionCard";
import { DeviceSummary } from "./DeviceSummary";
import { keptMusicResourceUri } from "./engineMusic";
import { KeepCollectionButton } from "./KeepCollectionButton";
import { keptCollectionRoute } from "./keptCollectionRoute";
import { playKept } from "./keptPlayPort";
import { useOfflineSurface } from "./musicOfflineContext";
import { useKeptShown } from "./useKeptMusic";

const CONTEXT = "device";
const NOTHING = { tracks: [], collections: [] };

/** Une taille lisible, ou rien quand le disque ne répond pas. */
function freeSpaceText(): string | null {
  try {
    return formatBytes(offlineDiskInfo().freeBytes);
  } catch {
    return null;
  }
}

export function OctaveDeviceScreen({ params, asHome = false }: OctaveScreenProps & { asHome?: boolean }) {
  const { t } = useTranslation("musicOffline");
  const { t: tm } = useTranslation("music");
  const surface = useOfflineSurface();
  const offline = useOfflineMode();
  const kept = useKeptShown();
  const page = useOctavePageScroll();
  const player = usePagesPlayer();
  const current = usePagesCurrentKey();
  const stacked = useOctaveStacked();
  const openCollection = useOpenKept();
  const model = useMemo(
    // `resolve` : un titre renommé depuis qu'il a été gardé reste à sa place dans sa playlist (comme le bureau).
    // Hors de la porte (droit refusé, rien d'Octave hors ligne ici) : rien de gardé ne se montre.
    () => (surface.visible ? deviceModel(kept.tracks, kept.collections, keptMusicResourceUri, { completeOnly: offline, resolve: (key) => kept.byKey.get(key) }) : NOTHING),
    [surface.visible, kept.tracks, kept.collections, kept.byKey, offline],
  );
  // Les playlists dans l'ordre de la bibliothèque en ligne (relu du cache d'Octave sans réseau), comme le bureau.
  const libraryOrder = useLibraryPlaylistOrder();
  const collections = useMemo(() => orderDeviceCollections(model.collections, libraryOrder), [model.collections, libraryOrder]);
  const open: DeviceCollection | null = collections.find((one) => one.key === params.c) ?? null;
  const tracks = open?.tracks ?? model.tracks;
  const contextId = open ? `${CONTEXT}:${open.key}` : CONTEXT;
  const covers = useMemo(() => (open ? keptCollectionCover(open, kept.tracks, { now: Date.now(), remote: !offline }) : []), [kept.tracks, offline, open]);
  const face = useCoverFace(open?.key ?? null, covers[0]);
  const meta = useCountAndDuration(tracks.length, tracks.reduce((sum, track) => sum + (track.durationMs ?? 0), 0));
  // Relue quand la liste change (un titre arrivé, un retrait) : jamais à chaque rendu.
  const free = useMemo(() => (kept.loaded && kept.tracks ? freeSpaceText() : null), [kept.loaded, kept.tracks]);
  const play = useCallback((index: number) => playKept(tracks, index, contextId), [tracks, contextId]);

  const none = kept.loaded && model.tracks.length === 0;
  const summary = kept.loaded && !none ? [t("view.summary", { tracks: tm("count.tracks", { count: tracks.length }), size: formatBytes(keptBytes(kept.tracks)) }), free ? t("view.freeOnDevice", { size: free }) : null].filter(Boolean).join(" ") : null;
  const header = open ? (
    <CollectionHead
      title={open.title} art={(size) => <PlaylistArtwork urls={covers} size={size} radius={HEAD_RADIUS} />} scrollY={page.scrollY} canPlay={tracks.length > 0}
      meta={<MetaLine parts={[open.subtitle, meta]} />} onPlay={() => playKept(tracks, 0, contextId)} onShuffle={() => player?.playShuffled(tracks, contextId)}
    >
      <KeepCollectionButton kind={open.kind} collectionKey={open.key.slice(open.key.indexOf(":") + 1)} title={open.title} subtitle={open.subtitle} tracks={open.tracks} />
    </CollectionHead>
  ) : (
    <>
      <GiantTitle size="page" max={46}>{t("view.title")}</GiantTitle>
      <Txt tone="ink2" style={st.summary}>{summary ?? t(offline ? "view.kicker" : "view.kickerOnline")}</Txt>
      <DeviceSummary offline={offline} canKeep={surface.library} />
      {none ? <EmptyState icon="arrow_line_down-regular" title={t("view.empty")} hint={t("view.emptyHint")} /> : null}
      <Shelf title={t("view.collections")} items={collections} keyOf={(one) => one.key} render={(one, w) => <DeviceCollectionCard collection={one} width={w} kept={kept.tracks} offline={offline} onOpen={openCollection} />} />
      {tracks.length > 0 ? <View style={st.tracks}><Title size="section">{t("view.tracks")}</Title></View> : null}
    </>
  );
  // La racine de l'onglet « Hors ligne », et l'accueil sans réseau : pas de retour. Empilée (une collection, ou ouverte
  // par-dessus le compte ou la pastille du mode hors ligne), elle le garde.
  const root = open === null && (asHome || !stacked);
  return (
    <MusicPage face={face}>
      <MusicList
        page={page} root={root} data={tracks} keyExtractor={(track) => track.key} ListHeaderComponent={header}
        renderItem={({ item, index }) => <TrackRow track={item} index={index} list={tracks} contextId={contextId} playing={current === item.key} onPlay={play} />}
      />
      {root ? <MusicHead page={page} title={t("view.title")} /> : <PageHead title={open?.title ?? t("view.title")} scrollY={page.scrollY} from={open ? HEAD_FROM : undefined} />}
    </MusicPage>
  );
}

/** Ouvrir une collection gardée : sur sa page quand elle est gardée aussi (son dernier ordre, ses poignées), sinon ici. */
function useOpenKept(): (key: string) => void {
  const router = useRouter();
  const qc = useQueryClient();
  return useCallback((key) => {
    const known = keptCollectionRoute(key, (target) => (target.kind === "liked"
      ? qc.getQueriesData({ queryKey: ["music", "liked"] }).some(([, data]) => data !== undefined)
      : qc.getQueryData(musicKeys.playlist(target.id)) !== undefined));
    router.push(known as Href);
  }, [qc, router]);
}

const st = StyleSheet.create({
  summary: { marginTop: 8, marginBottom: 18 },
  tracks: { marginTop: 32, marginBottom: 8 },
});
