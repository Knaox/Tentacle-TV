/**
 * Octave mobile — les étagères de l'accueil, dans l'ordre du bureau : les mixes du jour, les albums du moment, les nouveautés, « parce que
 * vous avez écouté », les artistes du moment, vos titres les plus écoutés, vos playlists. Une étagère vide ne s'écrit pas.
 */
import { memo } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { OctaveHomeView } from "@tentacle-tv/core/generated/octave/OctaveHomeView";
import type { MusicAlbum, MusicArtist, MusicPlaylist, MusicTrack } from "@tentacle-tv/shared/music";
import { Section, useKitSize } from "@/kit";
import { octavePaths } from "../../route/octavePaths";
import { AlbumCard, ArtistCard, PlaylistCard } from "../ui/Cards";
import { rowsOf } from "../ui/rowArt";
import { Shelf, albumSelf } from "../ui/Shelf";
import { TrackList } from "../ui/TrackList";
import { MIX_WIDTH, MixCard } from "./MixCard";

const album = (one: MusicAlbum, width: number) => <AlbumCard album={one} width={width} />;
const keyOf = ({ key }: { key: string }) => key;

export const ForYouTop = memo(function ForYouTop({ home }: { home: OctaveHomeView }) {
  const { t } = useTranslation("music");
  const { pad } = useKitSize();
  return (
    <>
      <Shelf title={t("octaveHome.mixes")} hint={t("octaveHome.mixesHint")} items={home.mixes} keyOf={(mix) => mix.id} render={(mix, w) => <MixCard mix={mix} width={w} />} width={pad ? MIX_WIDTH.pad : MIX_WIDTH.phone} />
      <Shelf title={t("octaveHome.recentAlbums")} items={rowsOf<MusicAlbum>(home.recentAlbums)} keyOf={keyOf} albumOf={albumSelf} render={album} />
    </>
  );
});

export const HomeShelves = memo(function HomeShelves({ home }: { home: OctaveHomeView }) {
  const { t } = useTranslation("music");
  const router = useRouter();
  const most = rowsOf<MusicTrack>(home.mostPlayed);
  return (
    <>
      <Shelf
        title={t("octaveHome.newInLibrary")} items={rowsOf<MusicAlbum>(home.newInLibrary)} keyOf={keyOf} render={album}
        // Les nouveautés sont des albums ; la bibliothèque s'ouvre sur les playlists : on vise l'onglet.
        onSeeAll={() => router.push(`${octavePaths.library}?tab=albums` as never)}
      />
      {home.because.map((row) => (
        <Shelf key={row.key} title={t("octaveHome.because", { artist: row.artist })} items={rowsOf<MusicAlbum>(row.albums)} keyOf={keyOf} albumOf={albumSelf} render={album} />
      ))}
      <Shelf title={t("octaveHome.recentArtists")} items={rowsOf<MusicArtist>(home.recentArtists)} keyOf={keyOf} render={(artist, w) => <ArtistCard artist={artist} width={w} />} />
      {most.length > 0 ? <Section title={t("home.mostPlayed")}><TrackList tracks={most} contextId="home:most" /></Section> : null}
      <Shelf title={t("home.playlists")} items={rowsOf<MusicPlaylist>(home.playlists)} keyOf={(playlist) => playlist.jellyfinId} render={(playlist, w) => <PlaylistCard playlist={playlist} width={w} />} onSeeAll={() => router.push(octavePaths.playlists as never)} />
    </>
  );
});
