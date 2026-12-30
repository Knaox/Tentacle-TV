import { memo } from "react";
import { Image, StyleSheet, View } from "react-native";
import { ProgressBar } from "../../controls/ProgressBar";
import { ListRow } from "../../list/ListRow";
import type { EpisodeRowModel } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * Une ligne d'épisode : sa vignette (la part lue au dégradé), son titre,
 * « Épisode 3 · 59 min · date », une coche s'il est vu. Celui qui se lit est
 * sur un fond léger, et le dit.
 *
 * Hauteur FIXE (`EPISODE_ROW_HEIGHT`) : la liste calcule son défilement au
 * point près. Deux lignes de précision y tiennent.
 */

const THUMB = { width: 178, height: 100 };
export const EPISODE_ROW_HEIGHT = 132;

export const EpisodeRow = memo(function EpisodeRow({
  episode,
  nowPlayingLabel,
  focusKey,
  onPress,
}: {
  episode: EpisodeRowModel;
  nowPlayingLabel: string;
  focusKey: string;
  onPress?: () => void;
}) {
  return (
    <ListRow
      focusKey={focusKey}
      minHeight={EPISODE_ROW_HEIGHT}
      leading={(
        <View style={styles.thumb}>
          {episode.imageUri ? <Image source={{ uri: episode.imageUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : null}
          {episode.progress !== undefined && !episode.watched ? <ProgressBar value={episode.progress} style={styles.progress} /> : null}
        </View>
      )}
      title={episode.title}
      note={episode.current ? `${episode.kicker} · ${nowPlayingLabel}` : episode.kicker}
      selected={episode.current}
      trailingIcon={episode.watched && !episode.current ? "check" : undefined}
      onPress={onPress}
    />
  );
});

const styles = StyleSheet.create({
  thumb: { ...THUMB, borderRadius: 13, overflow: "hidden", backgroundColor: PLAYER.bg3 },
  progress: { position: "absolute", left: 10, right: 10, bottom: 10 },
});
