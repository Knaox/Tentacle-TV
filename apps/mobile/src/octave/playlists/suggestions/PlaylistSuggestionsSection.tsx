/**
 * Octave mobile — la rubrique « Suggestions pour la suite » sous les titres d'une playlist (S1205) : un espace, un
 * titre de rubrique, et le lot de 5 titres que la lecture prendra après le dernier titre de la playlist (la règle :
 * `usePlaylistRubric`). Jamais mêlée à la liste : ni comptée, ni triée, ni filtrée, ni « Modifier ». Le titre qui
 * joue y est marqué comme dans la playlist. La demande part quand le défilement approche (deux écrans d'avance) :
 * une page qu'on ne descend pas ne demande rien.
 */
import { memo, useCallback } from "react";
import { useWindowDimensions, View, type LayoutChangeEvent } from "react-native";
import { runOnJS, useAnimatedReaction, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { Section } from "@/kit";
import { TrackRow } from "../../pages/ui/TrackRow";
import { TrackRowsSkeleton } from "../../pages/ui/ViewStates";
import { usePlaylistRubric } from "./usePlaylistSuggestions";

/** La demande part quand la rubrique n'est plus qu'à tant d'écrans sous le bas de l'écran. */
const REVEAL_SCREENS = 2;

interface Props {
  playlistId: string;
  /** Les titres de la playlist (son ordre naturel) : le ton de la demande, et ce qui n'est jamais proposé. */
  tracks: readonly MusicTrack[];
  scrollY: SharedValue<number>;
  onPlay: (key: string) => void;
}

export const PlaylistSuggestionsSection = memo(function PlaylistSuggestionsSection({ playlistId, tracks, scrollY, onPlay }: Props) {
  const { t } = useTranslation("music");
  const { height } = useWindowDimensions();
  const { tracks: suggested, currentKey, loading, reveal } = usePlaylistRubric(playlistId, tracks);
  const top = useSharedValue(-1);
  const onLayout = useCallback((event: LayoutChangeEvent) => { top.value = event.nativeEvent.layout.y; }, [top]);
  useAnimatedReaction(
    () => top.value >= 0 && scrollY.value + height * (1 + REVEAL_SCREENS) >= top.value,
    (near, before) => { if (near && !before) runOnJS(reveal)(); },
    [height, reveal],
  );
  const play = useCallback((index: number) => { const track = suggested?.[index]; if (track) onPlay(track.key); }, [onPlay, suggested]);
  return (
    <View onLayout={onLayout} collapsable={false}>
      {suggested ? (
        <Section title={t("suggestions.continuous.heading")}>
          {loading ? <TrackRowsSkeleton count={5} /> : suggested.map((track, index) => (
            <TrackRow key={track.key} track={track} index={index} list={suggested} contextId={`playlist:${playlistId}`} playing={track.key === currentKey} onPlay={play} />
          ))}
        </Section>
      ) : null}
    </View>
  );
});
