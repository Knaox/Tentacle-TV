import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { fonts } from "../../theme/tokens";
import type { ScrubCountdownModel } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * Le DÉCOMPTE du défilement, sous le temps visé, en une ligne : ce qui se
 * passera si l'on ne bouge plus, et quand — revenir où l'on était (« Retour à
 * 12:34 dans 5 s ») ou lire à la position visée (« Lecture dans 5 s »), selon
 * le réglage « Avance rapide » —, puis le geste de l'autre choix (« OK : lire
 * ici »). Des mots seulement : une barre, posée sur celle du film, se lisait
 * comme elle. Rien ne compte ici, rien n'y est focalisable.
 */
export const ScrubCountdown = memo(function ScrubCountdown({ model, appear }: {
  model: ScrubCountdownModel;
  /** 0 → 1 : son entrée, puis sa sortie (`Presented`), en fondu. */
  appear?: SharedValue<number>;
}) {
  const enter = useAnimatedStyle(() => ({ opacity: appear ? appear.value : 1 }));
  return (
    <Animated.Text style={[styles.label, enter]} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.85}>
      {model.hint ? `${model.label} · ${model.hint}` : model.label}
    </Animated.Text>
  );
});

const styles = StyleSheet.create({
  label: { ...fonts.text[500], fontSize: 24, lineHeight: 34, color: PLAYER.ink2, fontVariant: ["tabular-nums"] },
});
