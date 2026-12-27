/**
 * Octave mobile — les trois barres du titre EN COURS : elles dansent pendant la lecture, se posent en pause, et restent
 * immobiles avec le mouvement réduit ou l'économie d'énergie.
 *
 * Batterie : elles ne bougent QUE si on les voit (`useShownBeneathPlayer` : page regardée, lecteur plein écran fermé, app au
 * premier plan). Et c'est le SYSTÈME qui les anime (`calm-loops`) : une page d'album en lecture ne réveille plus l'app soixante
 * fois par seconde (10,6 % d'un cœur). Un binaire sans ce module les montre posées.
 */

import { memo } from "react";
import { processColor, StyleSheet, View } from "react-native";
import { useReducedMotion } from "react-native-reanimated";
import { usePowerSaver } from "@/core/powerSaver";
import { LoopBars } from "../../../../modules/calm-loops";
import { barsMotion } from "../../layout/onScreen";
import { useShownBeneathPlayer } from "../../layout/useOnScreen";
import { usePagesWantsPlay } from "../env/pagesPlayer";

export const NowPlayingBars = memo(function NowPlayingBars({ color }: { color: string }) {
  const reducedMotion = useReducedMotion();
  const saving = usePowerSaver();
  const playing = usePagesWantsPlay();
  const shown = useShownBeneathPlayer();
  const motion = barsMotion({ shown, playing, reducedMotion: reducedMotion || saving });
  return (
    <View style={styles.wrap} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      {LoopBars ? <LoopBars tint={processColor(color)} motion={motion} style={StyleSheet.absoluteFill} /> : RANKS.map((rank) => <View key={rank} style={[styles.bar, { backgroundColor: color }]} />)}
    </View>
  );
});

const RANKS = [0, 1, 2];

const styles = StyleSheet.create({
  // Trois barres de 3 points, à 2 d'écart.
  wrap: { flexDirection: "row", alignItems: "flex-end", width: 13, height: 14, gap: 2 },
  bar: { width: 3, height: 5.6, borderRadius: 1.5 },
});
