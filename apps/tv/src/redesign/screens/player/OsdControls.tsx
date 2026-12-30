import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { fonts } from "../../theme/tokens";
import { PlayerButton } from "./PlayerButton";
import { CONTROLS_HEIGHT } from "./playerLayout";
import type { PlayerLabels, PlayerTransport } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * La seule rangée de commandes. À gauche, la lecture : précédent, −10 s,
 * lecture/pause, +30 s, avance rapide, suivant — des dessins nus ; celui qui a
 * le focus se dit en toutes lettres à leur suite, un rond ne disant pas ce
 * qu'il fait. À droite, ce qui ouvre un volet : « Épisodes » (série),
 * « Pistes » (audio, sous-titres), « Qualité ».
 *
 * Clés de focus : `player:prev`, `player:seekback`, `player:playpause`,
 * `player:seekforward`, `player:scrub`, `player:next`, `player:episodes`,
 * `player:tracks`, `player:settings`.
 */

export interface OsdControlsProps {
  transport: PlayerTransport;
  paused: boolean;
  labels: PlayerLabels;
  onPlayPause?: () => void;
  onSeekBack?: () => void;
  onSeekForward?: () => void;
  onScrub?: () => void;
  onPrevious?: () => void;
  onNext?: () => void;
  onOpenEpisodes?: () => void;
  onOpenTracks?: () => void;
  onOpenSettings?: () => void;
}

type Named = "previous" | "seekBack" | "playPause" | "seekForward" | "seekMode" | "next";

/** Le nom du dessin focalisé. Un focus qui passe au voisin l'annonce AVANT le
 *  départ de l'ancien (ou après) : un départ n'efface que son propre nom. */
function useNamed() {
  const [named, setNamed] = useState<Named | null>(null);
  const [on] = useState(() => {
    const handler = (name: Named) => (focused: boolean) =>
      setNamed((current) => (focused ? name : current === name ? null : current));
    return {
      previous: handler("previous"), seekBack: handler("seekBack"), playPause: handler("playPause"),
      seekForward: handler("seekForward"), seekMode: handler("seekMode"), next: handler("next"),
    };
  });
  return { named, on };
}

export const OsdControls = memo(function OsdControls({
  transport,
  paused,
  labels,
  onPlayPause,
  onSeekBack,
  onSeekForward,
  onScrub,
  onPrevious,
  onNext,
  onOpenEpisodes,
  onOpenTracks,
  onOpenSettings,
}: OsdControlsProps) {
  const { named, on } = useNamed();
  const playPause = paused ? labels.play : labels.pause;
  const nameOf = useCallback((name: Named | null) => (name === null ? "" : name === "playPause" ? playPause : labels[name]), [labels, playPause]);
  return (
    <View style={styles.row} pointerEvents="box-none">
      {transport.hasPrevious ? (
        <PlayerButton icon="skipPrevious" label={labels.previous} focusKey="player:prev" onPress={onPrevious} onFocusChange={on.previous} />
      ) : null}
      <PlayerButton icon="seekBack" label={labels.seekBack} focusKey="player:seekback" onPress={onSeekBack} onFocusChange={on.seekBack} />
      <PlayerButton
        icon={paused ? "play" : "pause"}
        label={playPause}
        focusKey="player:playpause"
        onPress={onPlayPause}
        onFocusChange={on.playPause}
      />
      <PlayerButton icon="seekForward" label={labels.seekForward} focusKey="player:seekforward" onPress={onSeekForward} onFocusChange={on.seekForward} />
      <PlayerButton icon="fastForward" label={labels.seekMode} focusKey="player:scrub" onPress={onScrub} onFocusChange={on.seekMode} />
      {transport.hasNext ? (
        <PlayerButton icon="skipNext" label={labels.next} focusKey="player:next" onPress={onNext} onFocusChange={on.next} />
      ) : null}
      <View style={styles.name} pointerEvents="none">
        <Text style={styles.nameText} numberOfLines={1}>{nameOf(named)}</Text>
      </View>
      {transport.hasEpisodes ? (
        <PlayerButton icon="list" label={labels.episodes} text={labels.episodes} focusKey="player:episodes" onPress={onOpenEpisodes} />
      ) : null}
      <PlayerButton icon="subtitles" label={labels.tracks} text={labels.tracks} focusKey="player:tracks" onPress={onOpenTracks} />
      <PlayerButton icon="gauge" label={labels.quality} text={labels.quality} focusKey="player:settings" onPress={onOpenSettings} />
    </View>
  );
});

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 14, height: CONTROLS_HEIGHT },
  name: { flex: 1, paddingLeft: 12 },
  nameText: { ...fonts.text[600], fontSize: 26, color: PLAYER.ink2 },
});
