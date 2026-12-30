import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { PlayerButton } from "./PlayerButton";
import { CONTROLS_GAP, CONTROLS_HEIGHT, TIMELINE_WIDTH } from "./playerLayout";
import type { PlayerLabels, PlayerTransport } from "./playerTypes";

/**
 * La seule rangée de commandes. À gauche, la lecture : précédent (série),
 * −10 s, lecture/pause, +30 s, suivant (série) — des dessins nus. À droite, ce
 * qui ouvre un volet : « Épisodes » (série), « Pistes » (audio, sous-titres),
 * « Qualité ». L'avance rapide n'y est pas : elle est dans la barre, au-dessus.
 *
 * Clés de focus : `player:prev`, `player:seekback`, `player:playpause`,
 * `player:seekforward`, `player:next`, `player:episodes`, `player:tracks`,
 * `player:settings`. `inert` : le dessin seul, sans aucune cible.
 */

export interface OsdControlsProps {
  transport: PlayerTransport;
  paused: boolean;
  labels: PlayerLabels;
  inert?: boolean;
  onPlayPause?: () => void;
  onSeekBack?: () => void;
  onSeekForward?: () => void;
  onPrevious?: () => void;
  onNext?: () => void;
  onOpenEpisodes?: () => void;
  onOpenTracks?: () => void;
  onOpenSettings?: () => void;
}

export const OsdControls = memo(function OsdControls({
  transport, paused, labels, inert,
  onPlayPause, onSeekBack, onSeekForward, onPrevious, onNext, onOpenEpisodes, onOpenTracks, onOpenSettings,
}: OsdControlsProps) {
  return (
    <View style={styles.row} pointerEvents="box-none">
      {transport.hasPrevious ? (
        <PlayerButton icon="skipPrevious" label={labels.previous} focusKey="player:prev" onPress={onPrevious} inert={inert} />
      ) : null}
      <PlayerButton icon="seekBack" label={labels.seekBack} focusKey="player:seekback" onPress={onSeekBack} inert={inert} />
      <PlayerButton
        icon={paused ? "play" : "pause"}
        label={paused ? labels.play : labels.pause}
        focusKey="player:playpause"
        onPress={onPlayPause}
        inert={inert}
      />
      <PlayerButton icon="seekForward" label={labels.seekForward} focusKey="player:seekforward" onPress={onSeekForward} inert={inert} />
      {transport.hasNext ? (
        <PlayerButton icon="skipNext" label={labels.next} focusKey="player:next" onPress={onNext} inert={inert} />
      ) : null}
      <View style={styles.grow} pointerEvents="none" />
      {transport.hasEpisodes ? (
        <PlayerButton icon="list" label={labels.episodes} text={labels.episodes} focusKey="player:episodes" onPress={onOpenEpisodes} inert={inert} />
      ) : null}
      <PlayerButton icon="subtitles" label={labels.tracks} text={labels.tracks} focusKey="player:tracks" onPress={onOpenTracks} inert={inert} />
      <PlayerButton icon="gauge" label={labels.quality} text={labels.quality} focusKey="player:settings" onPress={onOpenSettings} inert={inert} />
    </View>
  );
});

const styles = StyleSheet.create({
  row: { width: TIMELINE_WIDTH, flexDirection: "row", alignItems: "center", gap: CONTROLS_GAP, height: CONTROLS_HEIGHT },
  grow: { flex: 1 },
});
