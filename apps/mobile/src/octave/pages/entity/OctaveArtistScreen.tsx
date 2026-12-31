/**
 * Octave mobile — un ARTISTE : son nom en grand, son portrait, ses titres phares (cinq, « Afficher plus » pour dix ; la file reprend
 * toujours les dix), puis ses parutions rangées par type. Un artiste d'ailleurs : ce que la bibliothèque a de lui y est montré et
 * joué comme le sien.
 */
import { useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { Button, Section, ToggleButton } from "@/kit";
import { PageHead } from "@/kit/shell";
import { useFavoriteGesture } from "../../collections/useFavoriteGesture";
import { useOctavePageScroll } from "../../layout/useOctavePageScroll";
import { OfflinePageFallback } from "../../offline/OfflinePageFallback";
import { useOfflinePage } from "../../offline/useOfflinePage";
import { ImportedTag } from "../../releases/ImportedAlbumMeta";
import { AlbumWarmupProvider, useAlbumWarmupPage } from "../env/albumWarmupScope";
import { ownershipOf } from "../env/owned";
import { usePagesPlayer } from "../env/pagesPlayer";
import { playFrom } from "../env/playFrom";
import { AlbumCard } from "../ui/Cards";
import { MusicPage, MusicScroll } from "../ui/MusicPage";
import { Shelf, albumSelf } from "../ui/Shelf";
import { TrackList } from "../ui/TrackList";
import { useCoverFace } from "../ui/useCoverFace";
import { TrackRowsSkeleton } from "../ui/ViewStates";
import { CollectionHead, HeadArtwork, MetaLine } from "./CollectionHead";
import { HeadWaiting } from "./HeadWaiting";
import { useEntityPage, useVisited } from "./entityPage";
import { PageProblem } from "./PageProblem";
import { HEAD_FROM } from "./TrackCollectionPage";

const HIDE = { artist: true } as const;
/** La silhouette de ses titres phares, avant qu'ils arrivent. */
const WAITING_TITLES = 5;
const NO_TRACKS: MusicTrack[] = [];

export function OctaveArtistScreen({ id }: { id: string }) {
  const { t } = useTranslation("music");
  const player = usePagesPlayer();
  const warm = useAlbumWarmupPage();
  const scroll = useOctavePageScroll(warm.motion);
  const query = useEntityPage("artist", id);
  const { view } = query;
  const data = view?.item;
  useVisited("artist", data);
  const [expanded, setExpanded] = useState(false);
  const top = view?.tracks ?? NO_TRACKS;
  const folded = view?.folded ?? top.length;
  const like = useFavoriteGesture(useMemo(() => (data ? { section: "artists" as const, item: data } : null), [data]));
  const face = useCoverFace(data?.key ?? null, view?.face);
  const contextId = `artist:${id}`;
  const page = useOfflinePage({ data, isPending: query.pending, isError: query.failed });

  if (page.view === "kept" || page.view === "offlineMissing") return <OfflinePageFallback keptKey={null} />;
  if (page.view === "error") return <PageProblem message={t("artist.notFound")} onRetry={query.reload} />;
  const releases = view?.releaseCount ?? 0;
  return (
    <AlbumWarmupProvider scope={warm.scope}>
      <MusicPage face={face}>
        <MusicScroll page={scroll}>
          {data ? (
            <CollectionHead
              title={data.name} art={data.imageUrl ? (size) => <HeadArtwork url={data.imageUrl} size={size} /> : undefined} scrollY={scroll.scrollY} canPlay={top.length > 0}
              onPlay={() => playFrom(player, top, 0, contextId)} onShuffle={() => player?.playShuffled(top, contextId)}
              meta={<>{releases > 0 ? <MetaLine parts={[t("views.releases", { count: releases })]} /> : null}{data.imported ? <ImportedTag /> : null}</>}
            >
              {like ? <ToggleButton icon="heart" on={like.on} label={like.label} onChange={like.toggle} /> : null}
            </CollectionHead>
          ) : <HeadWaiting />}
          {data ? null : <TrackRowsSkeleton count={WAITING_TITLES} />}
          {top.length > 0 ? (
            <Section title={t("artist.top")} style={st.top}>
              {/* La file reprend les DIX titres phares, repliés ou non : seul l'affichage se replie. */}
              <TrackList tracks={expanded ? top : top.slice(0, folded)} queue={top} contextId={contextId} hide={HIDE} />
              {top.length > folded ? (
                <View style={st.more}><Button size="small" onPress={() => setExpanded((was) => !was)}>{t(expanded ? "views.showLess" : "views.showMore")}</Button></View>
              ) : null}
            </Section>
          ) : null}
          {view?.releases.map(({ group, albums }) => (
            <Shelf key={group} title={t(`artist.${group}`)} items={albums} keyOf={(album) => album.key} albumOf={albumSelf} render={(album, w) => <AlbumCard album={album} ownership={ownershipOf(album)} width={w} />} />
          ))}
        </MusicScroll>
        <PageHead title={data?.name ?? ""} scrollY={scroll.scrollY} from={HEAD_FROM} />
      </MusicPage>
    </AlbumWarmupProvider>
  );
}

const st = StyleSheet.create({
  top: { marginTop: 14 },
  more: { flexDirection: "row", marginTop: 10 },
});
