/**
 * Octave mobile — une page de TITRES venue d'ailleurs (ambiance, mix, playlist d'une extension), composée par le moteur
 * (`entityPage.ts`) : la tête, les titres en liste virtualisée (ce que la bibliothèque a, montré et joué comme le sien), un pied libre.
 */
import { useCallback, type ReactElement, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { PageHead } from "@/kit/shell";
import { useOctavePageScroll } from "../../layout/useOctavePageScroll";
import { OfflinePageFallback } from "../../offline/OfflinePageFallback";
import { useOfflinePage } from "../../offline/useOfflinePage";
import { usePagesCurrentKey, usePagesPlayer } from "../env/pagesPlayer";
import { playFrom, playRow } from "../env/playFrom";
import { useRowsProbe } from "../env/rowPlayability";
import { MusicList, MusicPage } from "../ui/MusicPage";
import { TrackRow } from "../ui/TrackRow";
import { useCoverFace } from "../ui/useCoverFace";
import { TrackRowsSkeleton } from "../ui/ViewStates";
import { CollectionHead, HeadArtwork, MetaLine } from "./CollectionHead";
import type { EntityQuery } from "./entityPage";
import { HeadWaiting } from "./HeadWaiting";
import { PageProblem } from "./PageProblem";
import { useCountAndLength } from "./useCountAndLength";

const NO_TRACKS: MusicTrack[] = [];

interface TrackCollectionPageProps {
  query: EntityQuery<"playlist" | "mood" | "homeMix">;
  /** Un nom écrit par la page (un mix) à la place de celui de la vue. */
  title?: string;
  /** Une image composée (la mosaïque d'un mix) à la place de la sienne. */
  art?: (size: number) => ReactElement;
  /** Ce qui suit le compte de titres (« 3 titres de votre bibliothèque »). */
  extraMeta?: string | null;
  notFound: string;
  footer?: ReactElement | null;
  /** Après Aléatoire, selon les titres montrés : garder, aimer. */
  buttons?: (tracks: readonly MusicTrack[]) => ReactNode;
  /** Hors ligne sans la page : ses clés de collection gardée possibles (`offlinePageRule.ts`). */
  keptKeys?: readonly string[];
}

export function TrackCollectionPage({ query: { view, pending, failed, reload }, title: written, art, extraMeta, notFound, footer, buttons, keptKeys }: TrackCollectionPageProps) {
  const { t } = useTranslation("music");
  const player = usePagesPlayer();
  const current = usePagesCurrentKey();
  const page = useOctavePageScroll();
  const contextId = view?.contextId ?? "";
  const face = useCoverFace(view ? contextId : null, view?.face);
  const tracks = view?.tracks ?? NO_TRACKS;
  // Les titres pas encore sus : sondés à l'affichage, l'état arrive sur place.
  useRowsProbe(tracks);
  const play = useCallback((index: number) => playRow(player, tracks, index, contextId), [contextId, player, tracks]);
  const meta = useCountAndLength(view?.count ?? 0, view?.length);
  const offline = useOfflinePage({ data: view, isPending: pending, isError: failed }, keptKeys);

  if (offline.view === "kept" || offline.view === "offlineMissing") return <OfflinePageFallback keptKey={offline.keptKey} />;
  if (offline.view === "error") return <PageProblem message={notFound} onRetry={reload} />;
  const title = written ?? view?.title ?? "";
  const header = (
    <>
      {view ? (
        <CollectionHead
          title={title} art={art ?? ((size) => <HeadArtwork url={view.artworkUrl} size={size} />)} scrollY={page.scrollY}
          meta={<MetaLine parts={[meta, extraMeta]} />} canPlay={tracks.length > 0}
          onPlay={() => playFrom(player, tracks, 0, contextId)} onShuffle={() => player?.playShuffled(tracks, contextId)}
        >
          {buttons?.(tracks)}
        </CollectionHead>
      ) : <HeadWaiting />}
      {pending ? <TrackRowsSkeleton /> : null}
    </>
  );
  return (
    <MusicPage face={face}>
      <MusicList
        page={page} data={tracks} keyExtractor={(track) => track.key} accessibilityLabel={title || t("common.playAll")}
        renderItem={({ item, index }) => <TrackRow track={item} index={index} list={tracks} contextId={contextId} playing={current === item.key} onPlay={play} />}
        ListHeaderComponent={header} ListFooterComponent={footer ?? null}
      />
      <PageHead title={title} scrollY={page.scrollY} from={HEAD_FROM} />
    </MusicPage>
  );
}

/** Le nom paraît dans l'en-tête une fois passé dans la page. */
export const HEAD_FROM = 280;
