import { memo } from "react";
import { Image, StyleSheet, View } from "react-native";
import { ListRow } from "../../list/ListRow";
import type { EpisodeRowModel } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * Une ligne d'épisode : sa vignette, « 2. Gran Dillama », où l'on en est
 * (« Vu · 2:26 »), une coche s'il est vu. Celui qui se lit est sur un fond
 * léger, et le dit : « En cours de visionnage ».
 *
 * Hauteur FIXE (`EPISODE_ROW_HEIGHT`) : la liste calcule son défilement au
 * point près.
 */

const THUMB = { width: 178, height: 100 };
export const EPISODE_ROW_HEIGHT = 128;

export const EpisodeRow = memo(function EpisodeRow({ episode, focusKey, onPress }: {
  episode: EpisodeRowModel;
  focusKey: string;
  onPress?: () => void;
}) {
  return (
    <ListRow
      focusKey={focusKey}
      minHeight={EPISODE_ROW_HEIGHT}
      leading={(
        <View style={styles.thumb}>
          {episode.imageUri ? <Image source={{ uri: episode.imageUri }} style={styles.image} resizeMode="cover" fadeDuration={0} /> : null}
        </View>
      )}
      title={episode.title}
      note={episode.note}
      selected={episode.current}
      trailingIcon={episode.watched && !episode.current ? "check" : undefined}
      onPress={onPress}
    />
  );
});

const styles = StyleSheet.create({
  // L'image porte son arrondi elle-même : rogner une vue qui a un enfant coûterait une surface par ligne.
  thumb: { ...THUMB, borderRadius: 13, borderCurve: "circular", backgroundColor: PLAYER.bg3 },
  image: { ...THUMB, borderRadius: 13, borderCurve: "circular" },
});
