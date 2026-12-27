/**
 * Octave mobile — « Titres likés » : les favoris du compte, et à leur place ce qu'on vient d'aimer hors bibliothèque, « en attente »,
 * lisible tout de suite. Le dernier like en tête ; chercher, filtrer, trier, ranger (ordre gardé par le COMPTE, suivi en direct par
 * ses autres appareils). Ils arrivent par pages de 500 : ranger attend la fin.
 */
import { useMemo } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { LIKED_COLLECTION_KEY } from "@tentacle-tv/offline-core/music";
import { Button } from "@/kit";
import { KeepLikedButton } from "../../offline/KeepLikedButton";
import { OfflinePageFallback } from "../../offline/OfflinePageFallback";
import { useOfflinePage } from "../../offline/useOfflinePage";
import { CollectionHead, MetaLine } from "../../pages/entity/CollectionHead";
import { PageProblem } from "../../pages/entity/PageProblem";
import { useCountAndDuration } from "../../pages/entity/useCountAndDuration";
import { useOctaveNav } from "../../pages/env/nav";
import { usePagesPlayer } from "../../pages/env/pagesPlayer";
import { playFrom } from "../../pages/env/playFrom";
import { EmptyState } from "../../pages/ui/ViewStates";
import { LikedArt } from "../../pages/ui/LikedArt";
import { useLikedData } from "../data/useListData";
import { ListPage } from "./ListPage";

export function OctaveLikedScreen() {
  const { t } = useTranslation("music");
  const player = usePagesPlayer();
  const nav = useOctaveNav();
  const { liked, natural, order, total, loading } = useLikedData();
  const tracks = useMemo(() => order.rows.map((row) => row.track), [order.rows]);
  const allTracks = useMemo(() => natural.map((row) => row.track), [natural]);
  const page = useOfflinePage({ data: natural.length > 0 || liked.data ? true : undefined, isPending: liked.isPending, isError: liked.isError }, [LIKED_COLLECTION_KEY]);
  const meta = useCountAndDuration(total, natural.reduce((sum, row) => sum + (row.track.durationMs ?? 0), 0));

  // Hors ligne sans la liste gardée : les titres likés gardés sur l'appareil, sinon la page le dit.
  if (page.view === "kept" || page.view === "offlineMissing") return <OfflinePageFallback keptKey={page.keptKey} />;
  if (liked.isError && natural.length === 0) return <PageProblem onRetry={() => void liked.refetch()} />;
  return (
    <ListPage
      title={t("liked.title")} contextId="liked" natural={natural} order={order} loading={loading}
      head={({ scrollY }) => (
        <CollectionHead
          title={t("liked.title")} art={(size) => <LikedArt style={[st.art, { width: size, height: size }]} icon={Math.round(size * 0.42)} />} scrollY={scrollY}
          meta={liked.isPending ? null : <MetaLine parts={[total > 0 ? meta : null]} />} canPlay={tracks.length > 0}
          onPlay={() => playFrom(player, tracks, 0, "liked")} onShuffle={() => player?.playShuffled(tracks, "liked")}
        >
          {!loading && natural.length > 0 ? <KeepLikedButton tracks={allTracks} /> : null}
        </CollectionHead>
      )}
      empty={<EmptyState icon="heart-regular" title={t("views.likedEmptyTitle")} hint={t("liked.empty")} action={<Button kind="action" icon="magnifying_glass-regular" onPress={() => nav.search()}>{t("views.findMusic")}</Button>} />}
    />
  );
}

const st = StyleSheet.create({ art: { borderRadius: 22 } });
