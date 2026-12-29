/**
 * Octave mobile — « Titres likés » : les favoris du compte, et à leur place ce qu'on vient d'aimer hors bibliothèque, « en attente »,
 * lisible tout de suite. Le dernier like en tête ; chercher, filtrer, trier, ranger (ordre gardé par le COMPTE, suivi en direct par
 * ses autres appareils). Une très longue liste arrive par pages : ranger attend la fin.
 */
import { useMemo } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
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
import { useListPage } from "../data/useListPage";
import { ListPage } from "./ListPage";

/** La collection gardée des titres likés, sur l'appareil. */
const KEPT_LIKED = ["playlist:liked"] as const;

export function OctaveLikedScreen() {
  const { t } = useTranslation("music");
  const player = usePagesPlayer();
  const nav = useOctaveNav();
  const list = useListPage("liked");
  const { page: view, status } = list;
  const tracks = useMemo(() => list.rows.map((row) => row.track), [list.rows]);
  const page = useOfflinePage({ data: view, isPending: status === "loading", isError: status === "refused" }, KEPT_LIKED);
  const meta = useCountAndDuration(view?.total ?? 0, view?.durationMs ?? 0);

  // Hors ligne sans la liste gardée : les titres likés gardés sur l'appareil, sinon la page le dit.
  if (page.view === "kept" || page.view === "offlineMissing") return <OfflinePageFallback keptKey={page.keptKey} />;
  if (page.view === "error") return <PageProblem onRetry={() => void list.reload()} />;
  return (
    <ListPage
      title={t("liked.title")} contextId="liked" list={list}
      head={({ scrollY }) => (
        <CollectionHead
          title={t("liked.title")} art={(size) => <LikedArt style={[st.art, { width: size, height: size }]} icon={Math.round(size * 0.42)} />} scrollY={scrollY}
          meta={view ? <MetaLine parts={[view.total > 0 ? meta : null]} /> : null} canPlay={tracks.length > 0}
          onPlay={() => playFrom(player, tracks, 0, "liked")} onShuffle={() => player?.playShuffled(tracks, "liked")}
        >
          {list.tracks.length > 0 ? <KeepLikedButton tracks={list.tracks} /> : null}
        </CollectionHead>
      )}
      empty={<EmptyState icon="heart-regular" title={t("views.likedEmptyTitle")} hint={t("liked.empty")} action={<Button kind="action" icon="magnifying_glass-regular" onPress={() => nav.search()}>{t("views.findMusic")}</Button>} />}
    />
  );
}

const st = StyleSheet.create({ art: { borderRadius: 22 } });
