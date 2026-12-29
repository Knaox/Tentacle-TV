/**
 * Le titre en cours, qui le joue, et les deux gestes qu'on fait sur lui sans ouvrir de menu : une playlist, le cœur. Un geste
 * que le compte ne peut pas faire n'est pas là. Une panne, une attente se disent à la place de l'album.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { RoundButton, Title, ToggleButton, Txt } from "@/kit";
import { openPlaylistChooser } from "../../gestures/chooserStore";
import { useHeart } from "../../gestures/hearts";
import { useTrackGestures } from "../../gestures/useTrackGestures";
import { useMusic } from "../useMusic";

export const NowTitle = memo(function NowTitle() {
  const { t } = useTranslation("music");
  const track = useMusic((view) => view.snapshot.current);
  const artist = useMusic((view) => view.artist);
  const notice = useMusic((view) => view.notice);
  if (!track) return null;
  const album = track.album?.title;
  return (
    <View style={st.row}>
      <View style={st.words} accessible accessibilityRole="header" accessibilityLabel={[track.title, artist, album].filter(Boolean).join(", ")}>
        <Title size="card" lines={2}>{track.title}</Title>
        <Txt kind="body" tone={notice ? "key" : "ink2"} lines={1} style={st.note}>
          {notice ? t(notice) : [artist, album === track.title ? null : album].filter(Boolean).join(" · ")}
        </Txt>
      </View>
      <TrackGestures track={track} />
    </View>
  );
});

/** Le cœur seul (`heartOnly`) au pied d'Octave, où la place manque. */
export const TrackGestures = memo(function TrackGestures({ track, heartOnly, size = 46 }: { track: MusicTrack; heartOnly?: boolean; size?: number }) {
  const { t } = useTranslation("music");
  const actions = useTrackGestures();
  const liked = useHeart(track.key, track.favorite);
  return (
    <View style={st.gestures}>
      {!heartOnly && actions.canAddToPlaylist(track) ? <RoundButton kind="quiet" size={size} icon="plus-bold" label={t("playlist.addTo")} onPress={() => openPlaylistChooser(track)} /> : null}
      {actions.canLike(track) ? <ToggleButton kind="quiet" size={size} icon="heart" on={liked} label={t(liked ? "track.unlike" : "track.like")} onChange={() => actions.toggleLike(track)} /> : null}
    </View>
  );
});

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 8 },
  words: { flex: 1, minWidth: 0 },
  note: { marginTop: 6 },
  gestures: { flexDirection: "row", alignItems: "center", gap: 4, marginRight: -10 },
});
