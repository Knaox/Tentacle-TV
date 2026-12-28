import { useEffect, type ReactElement } from "react";
import { StyleSheet } from "react-native";
import Animated, { runOnJS, useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";

import { fadeTo, HARDLY } from "../motion/springs";
import type { SkinFace } from "../theme";

/** Un titre choisi du doigt dans la rangée : la scène passe de `from` à `to`. */
export interface Jump {
  from: number;
  to: number;
}

const FADE_MS = 340;

/** Les peaux pendant un saut : la voisine du départ porte déjà celle de l'arrivée, les couleurs ne passent par aucun autre film. */
export function jumpFaces(faces: SkinFace[], { from, to }: Jump): SkinFace[] {
  if (Math.abs(to - from) < 2 || !faces[to]) return faces;
  const step = Math.sign(to - from);
  const out = [...faces];
  for (let at = from + step; at !== to; at += step) out[at] = faces[to];
  return out;
}

/**
 * La page d'arrivée, en fondu par-dessus celle qu'on quitte ; dessous, la liste se pose sur la même page, puis celle-ci s'en va :
 * deux images identiques, rien ne se voit. Glisser jusqu'à un titre lointain aurait montré des pages vides.
 */
export function SceneJump({ jump: { from, to }, place, skinAt, onCovered, onLanded, children }: {
  jump: Jump; place: SharedValue<number>; skinAt: SharedValue<number>; onCovered: (index: number) => void; onLanded: () => void; children: ReactElement;
}) {
  // Le verre d'Apple né sous une vue tout à fait transparente ne paraît jamais.
  const shown = useSharedValue(HARDLY);
  useEffect(() => {
    let waiting = 0;
    const covered = () => {
      onCovered(to);
      // Le temps que la liste se dessine à sa nouvelle place.
      waiting = requestAnimationFrame(() => { waiting = requestAnimationFrame(() => { waiting = requestAnimationFrame(onLanded); }); });
    };
    skinAt.value = fadeTo(from + Math.sign(to - from), FADE_MS);
    place.value = fadeTo(to, FADE_MS);
    shown.value = fadeTo(1, FADE_MS, (finished) => {
      "worklet";
      if (finished) runOnJS(covered)();
    });
    return () => cancelAnimationFrame(waiting);
  // Un saut, un montage.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const style = useAnimatedStyle(() => ({ opacity: shown.value }));
  return <Animated.View pointerEvents="none" accessibilityElementsHidden importantForAccessibility="no-hide-descendants" style={[StyleSheet.absoluteFill, style]}>{children}</Animated.View>;
}
