/**
 * Octave mobile — une page de TITRES venue d'ailleurs (ambiance, mix, playlist d'une extension) : la tête, les titres en liste
 * virtualisée (ce que la bibliothèque a, montré et joué comme le sien), un pied libre.
 */
import { useCallback, useMemo, type ReactElement, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { ownedCount, useOwnedTracks, usePlayabilityProbe } from "@tentacle-tv/api-client";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { PageHead } from "@/kit/shell";
import { useOctavePageScroll } from "../../layout/useOctavePageScroll";
import { OfflinePageFallback } from "../../offline/OfflinePageFallback";
import { useOfflinePage } from "../../offline/useOfflinePage";
import { useOctavePagesProvider } from "../env/pagesEnv";
import { usePagesCurrentKey, usePagesPlayer } from "../env/pagesPlayer";
import { playFrom, playRow } from "../env/playFrom";
import { MusicList, MusicPage } from "../ui/MusicPage";
import { TrackRow } from "../ui/TrackRow";
import { useCoverFace } from "../ui/useCoverFace";
import { TrackRowsSkeleton } from "../ui/ViewStates";
import { CollectionHead, HeadArtwork, MetaLine } from "./CollectionHead";
import { HeadWaiting } from "./HeadWaiting";
import { PageProblem } from "./PageProblem";
import { useCountAndDuration } from "./useCountAndDuration";

const NO_TRACKS: MusicTrack[] = [];

export interface CollectionInfo {
  title: string;
  artworkUrl: string | null;
  /** Une image composée (la mosaïque d'un mix) à la place d'`artworkUrl`. */
  renderArt?: (size: number) => ReactElement;
  /** Ce qui suit le compte de titres (« 3 titres de votre bibliothèque »), selon ce qui est à soi. */
  extraMeta?: (owned: number) => string | null;
}

interface TrackCollectionPageProps {
  info: CollectionInfo | null;
  tracks: readonly MusicTrack[] | undefined;
  contextId: string;
  pending: boolean;
  failed: boolean;
  notFound: string;
  onRetry: () => void;
  footer?: ReactElement | null;
  /** Après Aléatoire, selon les titres montrés : garder, aimer. */
  buttons?: (tracks: readonly MusicTrack[]) => ReactNode;
  /** Hors ligne sans la page : ses clés de collection gardée possibles (`offlinePageRule.ts`). */
  keptKeys?: readonly string[];
}

export function TrackCollectionPage({ info, tracks: raw, contextId, pending, failed, notFound, onRetry, footer, buttons, keptKeys }: TrackCollectionPageProps) {
  const { t } = useTranslation("music");
  const player = usePagesPlayer();
  const current = usePagesCurrentKey();
  const page = useOctavePageScroll();
  const face = useCoverFace(info ? contextId : null, info?.artworkUrl);
  const { tracks } = useOwnedTracks(raw ?? NO_TRACKS);
  // Les titres pas encore sus : sondés à l'affichage, l'état arrive sur place.
  usePlayabilityProbe(useOctavePagesProvider(), tracks);
  const play = useCallback((index: number) => playRow(player, tracks, index, contextId), [contextId, player, tracks]);
  const meta = useCountAndDuration(tracks.length, tracks.reduce((sum, track) => sum + (track.durationMs ?? 0), 0));
  const owned = useMemo(() => ownedCount(tracks), [tracks]);
  const offline = useOfflinePage({ data: info, isPending: pending, isError: failed }, keptKeys);

  if (offline.view === "kept" || offline.view === "offlineMissing") return <OfflinePageFallback keptKey={offline.keptKey} />;
  if (offline.view === "error") return <PageProblem message={notFound} onRetry={onRetry} />;
  const header = (
    <>
      {info ? (
        <CollectionHead
          title={info.title} art={info.renderArt ?? ((size) => <HeadArtwork url={info.artworkUrl} size={size} />)} scrollY={page.scrollY}
          meta={<MetaLine parts={[meta, info.extraMeta?.(owned)]} />} canPlay={tracks.length > 0}
          onPlay={() => playFrom(player, tracks, 0, contextId)} onShuffle={() => player?.playShuffled(tracks, contextId)}
        >
          {pending ? null : buttons?.(tracks)}
        </CollectionHead>
      ) : <HeadWaiting />}
      {pending ? <TrackRowsSkeleton /> : null}
    </>
  );
  return (
    <MusicPage face={face}>
      <MusicList
        page={page} data={pending ? NO_TRACKS : (tracks as MusicTrack[])} keyExtractor={(track) => track.key} accessibilityLabel={info?.title ?? t("common.playAll")}
        renderItem={({ item, index }) => <TrackRow track={item} index={index} list={tracks} contextId={contextId} playing={current === item.key} onPlay={play} />}
        ListHeaderComponent={header} ListFooterComponent={footer ?? null}
      />
      <PageHead title={info?.title ?? ""} scrollY={page.scrollY} from={HEAD_FROM} />
    </MusicPage>
  );
}

/** Le nom paraît dans l'en-tête une fois passé dans la page. */
export const HEAD_FROM = 280;
