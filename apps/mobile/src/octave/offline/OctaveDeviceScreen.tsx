/**
 * Octave (mobile) — « SUR CET APPAREIL » : la musique gardée, lisible sans réseau. Combien, quelle place, ce qui arrive, le mode hors
 * ligne et la tenue à jour ; puis les playlists et les albums, et tous les titres. Une collection s'ouvre comme une page EMPILÉE
 * (`?c=`) ; une playlist dont la page est gardée s'ouvre SUR SA PAGE (`route`). C'est aussi l'accueil d'Octave hors ligne (`asHome`).
 * Le moteur compose tout (`octave.kept › view`) : ordre de la bibliothèque, jaquettes du disque, titres renommés.
 */
import { useCallback, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import type { KeptCard } from "@tentacle-tv/core/generated/octave/KeptCard";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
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
import { useKept } from "./askKept";
import { DeviceCollectionCard } from "./DeviceCollectionCard";
import { DeviceSummary } from "./DeviceSummary";
import { KeepCollectionButton } from "./KeepCollectionButton";
import { playKept } from "./keptPlayPort";

const CONTEXT = "device";
const NO_TRACKS: MusicTrack[] = [];

/** Une taille lisible, ou rien quand le disque ne répond pas. */
function freeSpaceText(): string | null {
  try {
    return formatBytes(offlineDiskInfo().freeBytes);
  } catch {
    return null;
  }
}

export function OctaveDeviceScreen({ params, asHome = false }: OctaveScreenProps & { asHome?: boolean }) {
  const { t, i18n } = useTranslation("musicOffline");
  const { t: tm } = useTranslation("music");
  const offline = useOfflineMode();
  const page = useOctavePageScroll();
  const player = usePagesPlayer();
  const current = usePagesCurrentKey();
  const stacked = useOctaveStacked();
  const openCollection = useOpenKept();
  // Hors de la porte (droit refusé, rien d'Octave hors ligne ici), le moteur ne montre rien de gardé.
  const { data: view } = useKept<"view">({ what: "view", lang: i18n.language, ...(params.c ? { key: params.c } : {}) });
  const open = view?.open ?? null;
  const tracks = (view?.tracks ?? NO_TRACKS) as unknown as MusicTrack[];
  const contextId = open ? `${CONTEXT}:${open.key}` : CONTEXT;
  const face = useCoverFace(open?.key ?? null, open?.covers[0]);
  const meta = useCountAndDuration(tracks.length, view?.durationMs ?? 0);
  // Relue quand la page change (un titre arrivé, un retrait) : jamais à chaque rendu.
  const free = useMemo(() => (view ? freeSpaceText() : null), [view]);
  const play = useCallback((index: number) => playKept(tracks, index, contextId), [tracks, contextId]);

  const none = view !== undefined && !open && tracks.length === 0;
  const summary = view && !none ? [t("view.summary", { tracks: tm("count.tracks", { count: tracks.length }), size: view.sizeText }), free ? t("view.freeOnDevice", { size: free }) : null].filter(Boolean).join(" · ") : null;
  // Une collection s'ouvre : rien tant qu'elle n'est pas lue, jamais la page entière le temps d'une image.
  const header = params.c && !view ? null : open ? (
    <CollectionHead
      title={open.title} art={(size) => <PlaylistArtwork urls={open.covers} size={size} radius={HEAD_RADIUS} />} scrollY={page.scrollY} canPlay={tracks.length > 0}
      meta={<MetaLine parts={[open.subtitle, meta]} />} onPlay={() => playKept(tracks, 0, contextId)} onShuffle={() => player?.playShuffled(tracks, contextId)}
    >
      <KeepCollectionButton kind={open.kind as "album" | "playlist"} collectionKey={open.key.slice(open.key.indexOf(":") + 1)} title={open.title} subtitle={open.subtitle} tracks={tracks} />
    </CollectionHead>
  ) : (
    <>
      <GiantTitle size="page" max={46}>{t("view.title")}</GiantTitle>
      <Txt tone="ink2" style={st.summary}>{summary ?? t(offline ? "view.kicker" : "view.kickerOnline")}</Txt>
      <DeviceSummary />
      {none ? <EmptyState icon="arrow_line_down-regular" title={t("view.empty")} hint={t("view.emptyHint")} /> : null}
      <Shelf title={t("view.collections")} items={view?.collections ?? []} keyOf={(one) => one.key} render={(one, w) => <DeviceCollectionCard collection={one} width={w} onOpen={openCollection} />} />
      {tracks.length > 0 ? <View style={st.tracks}><Title size="section">{t("view.tracks")}</Title></View> : null}
    </>
  );
  // La racine de l'onglet « Hors ligne », et l'accueil sans réseau : pas de retour. Empilée (une collection, ou ouverte
  // par-dessus le compte ou la pastille du mode hors ligne), elle le garde.
  const root = !params.c && (asHome || !stacked);
  return (
    <MusicPage face={face}>
      <MusicList
        page={page} root={root} data={tracks} keyExtractor={(track) => track.key} ListHeaderComponent={header}
        renderItem={({ item, index }) => <TrackRow track={item} index={index} list={tracks} contextId={contextId} playing={current === item.key} onPlay={play} />}
      />
      {root ? <MusicHead page={page} title={t("view.title")} /> : <PageHead title={open?.title ?? (view || !params.c ? t("view.title") : "")} scrollY={page.scrollY} from={open ? HEAD_FROM : undefined} />}
    </MusicPage>
  );
}

/** Ouvrir une collection gardée : sur SA page quand elle est gardée aussi (son dernier ordre, ses poignées), sinon ici. */
function useOpenKept(): (card: KeptCard) => void {
  const router = useRouter();
  return useCallback(({ key, route }) => router.push((route ?? `${octavePaths.device}?c=${encodeURIComponent(key)}`) as Href), [router]);
}

const st = StyleSheet.create({
  summary: { marginTop: 8, marginBottom: 18 },
  tracks: { marginTop: 32, marginBottom: 8 },
});
