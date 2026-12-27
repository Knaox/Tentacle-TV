/**
 * Octave mobile — les étagères de l'accueil, dans l'ordre du bureau : les mixes du jour, les albums du moment, les nouveautés, « parce que
 * vous avez écouté », les artistes du moment, vos titres les plus écoutés, vos playlists. Une étagère vide ne s'écrit pas.
 */
import { memo } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import type { MusicHomeResponse } from "@tentacle-tv/shared/music";
import { Section, useKitSize } from "@/kit";
import { AlbumCard, ArtistCard, PlaylistCard } from "../ui/Cards";
import { Shelf, albumSelf } from "../ui/Shelf";
import { TrackList } from "../ui/TrackList";
import { MIX_WIDTH, MixCard } from "./MixCard";

const MOST_SHOWN = 5;

export const ForYouTop = memo(function ForYouTop({ home: { forYou } }: { home: MusicHomeResponse }) {
  const { t } = useTranslation("music");
  const { pad } = useKitSize();
  if (!forYou) return null;
  return (
    <>
      <Shelf title={t("octaveHome.mixes")} hint={t("octaveHome.mixesHint")} items={forYou.mixes} keyOf={(mix) => mix.id} render={(mix, w) => <MixCard mix={mix} width={w} />} width={pad ? MIX_WIDTH.pad : MIX_WIDTH.phone} />
      <Shelf title={t("octaveHome.recentAlbums")} items={forYou.recentAlbums} keyOf={(album) => album.key} albumOf={albumSelf} render={(album, w) => <AlbumCard album={album} width={w} />} />
    </>
  );
});

export const HomeShelves = memo(function HomeShelves({ home }: { home: MusicHomeResponse }) {
  const { t } = useTranslation("music");
  const router = useRouter();
  const { forYou, recentlyAdded, mostPlayed, playlists } = home;
  const most = mostPlayed.slice(0, MOST_SHOWN);
  return (
    <>
      <Shelf
        title={t("octaveHome.newInLibrary")} items={recentlyAdded} keyOf={(album) => album.key} render={(album, w) => <AlbumCard album={album} width={w} />}
        // Les nouveautés sont des albums ; la bibliothèque s'ouvre sur les playlists : on vise l'onglet.
        onSeeAll={() => router.push(`${octavePaths.library}?tab=albums` as never)}
      />
      {forYou?.because.map((row) => (
        <Shelf key={row.artist.key} title={t("octaveHome.because", { artist: row.artist.name })} items={row.albums} keyOf={(album) => album.key} albumOf={albumSelf} render={(album, w) => <AlbumCard album={album} width={w} />} />
      ))}
      {forYou ? <Shelf title={t("octaveHome.recentArtists")} items={forYou.recentArtists} keyOf={(artist) => artist.key} render={(artist, w) => <ArtistCard artist={artist} width={w} />} /> : null}
      {most.length > 0 ? <Section title={t("home.mostPlayed")}><TrackList tracks={most} contextId="home:most" /></Section> : null}
      <Shelf title={t("home.playlists")} items={playlists} keyOf={(playlist) => playlist.jellyfinId} render={(playlist, w) => <PlaylistCard playlist={playlist} width={w} />} onSeeAll={() => router.push(octavePaths.playlists as never)} />
    </>
  );
});
