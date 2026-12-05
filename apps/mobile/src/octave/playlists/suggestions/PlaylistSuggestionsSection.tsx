/**
 * Octave mobile — la rubrique « Suggestions pour la suite » sous les titres d'une playlist (S1205) : un espace, un
 * titre de rubrique, et le lot de 5 titres que la lecture prendra après le dernier titre de la playlist (la règle :
 * `usePlaylistRubric`). Jamais mêlée à la liste : ni comptée, ni triée, ni filtrée, ni « Modifier ». Le titre qui
 * joue y est marqué comme dans la playlist. La demande part quand le défilement approche (deux écrans d'avance) :
 * une page qu'on ne descend pas ne demande rien.
 */

import { memo, useCallback, useMemo } from "react";
import { StyleSheet, Text, View, useWindowDimensions, type LayoutChangeEvent } from "react-native";
import { runOnJS, useAnimatedReaction, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Sparkles } from "lucide-react-native";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { typography } from "@/theme";
import { TrackRow } from "../../pages";
import { TrackRowsSkeleton } from "../../pages/ui/ViewStates";
import { useOctaveColors } from "../../theme/octaveColors";
import { usePlaylistRubric } from "./usePlaylistSuggestions";

interface Props {
  playlistId: string;
  /** Les titres de la playlist (son ordre naturel) : le ton de la demande, et ce qui n'est jamais proposé. */
  tracks: readonly MusicTrack[];
  scrollY: SharedValue<number>;
  gutter: number;
  onPlay: (key: string) => void;
}

/** La demande part quand la rubrique n'est plus qu'à tant d'écrans sous le bas de l'écran. */
const REVEAL_SCREENS = 2;

export const PlaylistSuggestionsSection = memo(function PlaylistSuggestionsSection({ playlistId, tracks, scrollY, gutter, onPlay }: Props) {
  const { t } = useTranslation("music");
  const colors = useOctaveColors();
  const { height } = useWindowDimensions();
  const { rubric, reveal } = usePlaylistRubric(playlistId, tracks);
  const top = useSharedValue(-1);
  const onLayout = useCallback((e: LayoutChangeEvent) => {
    top.value = e.nativeEvent.layout.y;
  }, [top]);
  useAnimatedReaction(
    () => top.value >= 0 && scrollY.value + height * (1 + REVEAL_SCREENS) >= top.value,
    (near, before) => {
      if (near && !before) runOnJS(reveal)();
    },
    [height, reveal],
  );

  const shown = useMemo(() => {
    if (!rubric || rubric.kind === "loading") return null;
    if (rubric.kind === "page") return { tracks: rubric.tracks, playingIndex: -1 };
    return { tracks: rubric.items.map((item) => item.track), playingIndex: rubric.items.findIndex((item) => item.uid === rubric.currentUid) };
  }, [rubric]);
  const play = useCallback((index: number) => {
    const track = shown?.tracks[index];
    if (track) onPlay(track.key);
  }, [onPlay, shown]);

  return (
    <View onLayout={onLayout} collapsable={false}>
      {rubric ? (
        <View style={styles.section}>
          <View style={[styles.heading, { paddingHorizontal: gutter }]}>
            <Sparkles size={16} color={colors.accentText} />
            <Text style={[typography.subtitle, { color: colors.text }]} accessibilityRole="header">
              {t("suggestions.continuous.heading")}
            </Text>
          </View>
          {shown ? (
            shown.tracks.map((track, index) => (
              <TrackRow
                key={track.key}
                track={track}
                index={index}
                list={shown.tracks}
                contextId={`playlist:${playlistId}`}
                playing={index === shown.playingIndex}
                onPlay={play}
                gutter={gutter}
              />
            ))
          ) : (
            <TrackRowsSkeleton count={5} gutter={gutter} />
          )}
        </View>
      ) : null}
    </View>
  );
});

const styles = StyleSheet.create({
  section: { paddingTop: 28 },
  heading: { flexDirection: "row", alignItems: "center", gap: 8, paddingBottom: 8 },
});
