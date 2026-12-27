/**
 * Octave mobile — un ARTISTE : son nom en grand, son portrait, ses titres phares (cinq, « Afficher plus » pour dix ; la file reprend
 * toujours les dix), puis ses parutions rangées par type. Un artiste d'ailleurs : ce que la bibliothèque a de lui y est montré et
 * joué comme le sien.
 */
import { useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useMusicArtistEntity, useOwnedAlbums, useOwnedTracks, useRecordMusicVisit } from "@tentacle-tv/api-client";
import { ARTIST_TOP_FOLDED, ARTIST_TOP_MAX, groupReleases } from "@tentacle-tv/shared/octave";
import type { MusicAlbum } from "@tentacle-tv/shared/music";
import { Button, Section, ToggleButton } from "@/kit";
import { PageHead } from "@/kit/shell";
import { useFavoriteGesture } from "../../collections/useFavoriteGesture";
import { useOctavePageScroll } from "../../layout/useOctavePageScroll";
import { OfflinePageFallback } from "../../offline/OfflinePageFallback";
import { useOfflinePage } from "../../offline/useOfflinePage";
import { ImportedTag } from "../../releases/ImportedAlbumMeta";
import { AlbumWarmupProvider, useAlbumWarmupPage } from "../env/albumWarmupScope";
import { useDeviceStore, useOctaveOwner, useOctavePagesProvider } from "../env/pagesEnv";
import { usePagesPlayer } from "../env/pagesPlayer";
import { playFrom } from "../env/playFrom";
import { AlbumCard } from "../ui/Cards";
import { MusicPage, MusicScroll } from "../ui/MusicPage";
import { Shelf } from "../ui/Shelf";
import { TrackList } from "../ui/TrackList";
import { useCoverFace } from "../ui/useCoverFace";
import { TrackRowsSkeleton } from "../ui/ViewStates";
import { CollectionHead, HeadArtwork, MetaLine } from "./CollectionHead";
import { HeadWaiting } from "./HeadWaiting";
import { PageProblem } from "./PageProblem";
import { HEAD_FROM } from "./TrackCollectionPage";

const NO_ALBUMS: MusicAlbum[] = [];
const HIDE = { artist: true } as const;

export function OctaveArtistScreen({ id }: { id: string }) {
  const { t } = useTranslation("music");
  const player = usePagesPlayer();
  const warm = useAlbumWarmupPage();
  const scroll = useOctavePageScroll(warm.motion);
  const artist = useMusicArtistEntity(useOctavePagesProvider(), id);
  const { data } = artist;
  useRecordMusicVisit(useDeviceStore(), useOctaveOwner(), "artist", artist.isPlaceholder ? undefined : data);
  const [expanded, setExpanded] = useState(false);
  const { tracks: top } = useOwnedTracks(useMemo(() => (data?.topTracks ?? []).slice(0, ARTIST_TOP_MAX), [data]));
  const albums = useOwnedAlbums(data?.albums ?? NO_ALBUMS);
  const groups = useMemo(() => groupReleases(albums), [albums]);
  const like = useFavoriteGesture(useMemo(() => (data ? { section: "artists" as const, item: data } : null), [data]));
  const face = useCoverFace(data?.key ?? null, data?.imageUrl ?? data?.albums?.[0]?.artworkUrl);
  const contextId = `artist:${id}`;
  const page = useOfflinePage(artist);

  if (page.view === "kept" || page.view === "offlineMissing") return <OfflinePageFallback keptKey={null} />;
  if (page.view === "error") return <PageProblem message={t("artist.notFound")} onRetry={() => void artist.refetch()} />;
  const releases = data?.albums?.length ?? 0;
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
          {data ? null : <TrackRowsSkeleton count={ARTIST_TOP_FOLDED} />}
          {top.length > 0 ? (
            <Section title={t("artist.top")} style={st.top}>
              {/* La file reprend les DIX titres phares, repliés ou non : seul l'affichage se replie. */}
              <TrackList tracks={expanded ? top : top.slice(0, ARTIST_TOP_FOLDED)} queue={top} contextId={contextId} hide={HIDE} />
              {top.length > ARTIST_TOP_FOLDED ? (
                <View style={st.more}><Button size="small" onPress={() => setExpanded((was) => !was)}>{t(expanded ? "views.showLess" : "views.showMore")}</Button></View>
              ) : null}
            </Section>
          ) : null}
          {groups.map(({ group, albums: shown }) => (
            <Shelf key={group} title={t(`artist.${group}`)} items={shown} keyOf={(one) => one.album.key} albumOf={(one) => one.album} render={({ album, ownership }, w) => <AlbumCard album={album} ownership={ownership} width={w} />} />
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
