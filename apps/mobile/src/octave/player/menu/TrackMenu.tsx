/**
 * Les gestes du titre en cours, depuis le mini-lecteur (appui long) et « À l'écoute » (« ⋯ ») : le ranger, l'aimer, le garder,
 * aller à son album ou à son artiste, et ARRÊTER LA MUSIQUE. Un geste que le compte n'a pas ne se propose pas.
 */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { openPlaylistChooser, useLiked } from "@tentacle-tv/api-client";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { OptionRow, Picture, Title, Txt } from "@/kit";
import { SheetScroll, toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { MusicOfflineContext } from "../../offline/musicOfflineContext";
import { useMusicOfflineProvider } from "../../offline/useMusicOfflineProvider";
import { useMusicOfflineSurface } from "../../offline/useMusicOfflineSurface";
import { useTrackKeep } from "../../pages/actions/useTrackKeep";
import { useMobileTrackActions } from "../../pages/env/useMobileActionsUi";
import { goToMusicPage } from "../goToMusicPage";
import { music } from "../music";
import { useCover } from "../useCover";
import { useMusic } from "../useMusic";

interface TrackMenuProps {
  track: MusicTrack;
  /** Referme la feuille : toujours avant d'aller ailleurs. */
  onDone: () => void;
}

/** La porte du hors ligne vit dans Octave : hors de lui (films, « À l'écoute »), le menu la tient le temps qu'il est ouvert. */
export const TrackMenu = memo(function TrackMenu(props: TrackMenuProps) {
  const provider = useMusicOfflineProvider();
  const surface = useMusicOfflineSurface(provider);
  const value = useMemo(() => ({ provider, surface }), [provider, surface]);
  return <MusicOfflineContext.Provider value={value}><Rows {...props} /></MusicOfflineContext.Provider>;
});

function Rows({ track, onDone }: TrackMenuProps) {
  const { t } = useTranslation("music");
  const { t: tKept } = useTranslation("musicOffline");
  const cover = useCover(useMusic((view) => view.artwork), track.artworkUrl);
  const artist = useMusic((view) => view.artist);
  const albumPath = useMusic((view) => view.albumPath);
  const artistPath = useMusic((view) => view.artistPath);
  const actions = useMobileTrackActions();
  const liked = useLiked(track.key, track.favorite);
  const keep = useTrackKeep(track);
  const then = (act: () => void) => () => {
    onDone();
    act();
  };
  const stop = () => {
    haptic("commit");
    music.stop();
    toast({ text: t("listening.stopped"), icon: "stop-regular" });
  };
  return (
    <SheetScroll>
      <View style={st.head}>
        <View style={st.cover}><Picture source={cover} shape="square" radius={12} icon="music_notes-regular" /></View>
        <View style={st.words}>
          <Title size="item" lines={2}>{track.title}</Title>
          <Txt kind="note" tone="ink2" lines={1} style={st.artist}>{artist}</Txt>
        </View>
      </View>
      {actions.canAddToPlaylist(track) ? <OptionRow icon="playlist-regular" title={t("playlist.addTo")} onPress={then(() => openPlaylistChooser(track))} /> : null}
      {actions.canLike(track) ? <OptionRow icon={liked ? "heart-fill" : "heart-regular"} title={t(liked ? "track.unlike" : "track.like")} onPress={then(() => actions.toggleLike(track))} /> : null}
      {keep.state === "none" ? null : <OptionRow icon={keep.state === "keep" ? "arrow_line_down-regular" : "check_circle-regular"} title={tKept(keep.state === "keep" ? "keep" : "remove")} onPress={then(keep.run)} />}
      {albumPath ? <OptionRow icon="vinyl_record-regular" title={t("track.goToAlbum")} onPress={then(() => goToMusicPage(albumPath))} /> : null}
      {artistPath ? <OptionRow icon="user-regular" title={t("track.goToArtist")} onPress={then(() => goToMusicPage(artistPath))} /> : null}
      <OptionRow icon="stop-regular" title={t("listening.stop")} onPress={then(stop)} />
    </SheetScroll>
  );
}

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 14, marginBottom: 10 },
  cover: { width: 60 },
  words: { flex: 1, minWidth: 0 },
  artist: { marginTop: 4 },
});
