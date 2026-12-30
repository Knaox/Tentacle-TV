import { memo, useLayoutEffect, useRef } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, {
  Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withSequence, withTiming, type SharedValue,
} from "react-native-reanimated";
import { BrandGradient } from "../../brand/BrandGradient";
import { MOTION_ENABLED } from "../../motion/motion";
import { fonts, white } from "../../theme/tokens";
import type { ScrubCountdownModel } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * Le DÉCOMPTE du défilement, sous le temps visé : ce qui se passera si l'on ne
 * bouge plus, et quand — revenir où l'on était (« Retour à 12:34 dans 5 s »)
 * ou lire à la position visée (« Lecture dans 5 s »), selon le réglage
 * « Avance rapide » —, puis le geste de l'autre choix (« OK : lire ici »).
 * Dessous, une barre au dégradé se vide avec le temps.
 *
 * Le décompte est une valeur reçue (secondes restantes, sur combien, et sa
 * course) : rien ne compte ici. `live` : la barre GLISSE sur le fil
 * d'interface (un `transform`), d'un seul tenant, de la relance — sa course,
 * `run` — à l'échéance ; les secondes affichées ne la touchent plus : un
 * minuteur JS en retard ne l'arrête plus à chaque seconde, et une relance dans
 * la seconde affichée la remplit aussitôt. Sans (banc), ou animations
 * réduites, elle se pose à la seconde. Rien n'y est focalisable.
 */

const BAR = { width: 220, height: 6 };

export const ScrubCountdown = memo(function ScrubCountdown({ model, appear }: {
  model: ScrubCountdownModel;
  /** 0 → 1 : son entrée, puis sa sortie (`Presented`), en fondu. */
  appear?: SharedValue<number>;
}) {
  const { remaining, total } = model.countdown;
  const reduced = useReducedMotion();
  const fill = useSharedValue(total > 0 ? Math.min(1, remaining / total) : 0);
  const glides = !!model.live && !reduced && MOTION_ENABLED;
  // Ce qui reste au départ d'une course : lu quand elle part, jamais à ses secondes.
  const left = useRef(remaining);
  left.current = remaining;
  // Posée : à chaque seconde.
  useLayoutEffect(() => {
    if (!glides) fill.value = total > 0 ? Math.min(1, remaining / total) : 0;
  }, [glides, remaining, total, fill]);
  // Glissée : une fois par course, jusqu'à l'échéance.
  useLayoutEffect(() => {
    if (!glides) return;
    const seconds = left.current;
    const from = total > 0 ? Math.min(1, seconds / total) : 0;
    fill.value = withSequence(withTiming(from, { duration: 0 }), withTiming(0, { duration: seconds * 1000, easing: Easing.linear }));
  }, [glides, model.run, total, fill]);
  const enter = useAnimatedStyle(() => ({ opacity: appear ? appear.value : 1 }));
  const drain = useAnimatedStyle(() => ({ transform: [{ translateX: -(1 - fill.value) * BAR.width }] }));
  const said = model.hint ? `${model.label} · ${model.hint}` : model.label;
  return (
    <Animated.View style={[styles.block, enter]} pointerEvents="none" accessible accessibilityLabel={said}>
      <Text style={styles.label} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.85}>{said}</Text>
      <View style={styles.track}>
        <Animated.View style={[StyleSheet.absoluteFill, drain]}>
          <BrandGradient />
        </Animated.View>
      </View>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  block: { alignItems: "center", gap: 8 },
  label: { ...fonts.text[500], fontSize: 24, lineHeight: 34, color: PLAYER.ink2, fontVariant: ["tabular-nums"] },
  track: { width: BAR.width, height: BAR.height, borderRadius: BAR.height / 2, overflow: "hidden", backgroundColor: white(0.26) },
});
