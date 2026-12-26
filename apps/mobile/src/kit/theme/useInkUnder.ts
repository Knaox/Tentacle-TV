import { useState } from "react";
import { runOnJS, useAnimatedReaction, useSharedValue, type SharedValue } from "react-native-reanimated";

import { statusInkAt, type StatusInk } from "./sceneEdge";
import { usePageEdge } from "./SkinProvider";

/**
 * L'encre qu'il faut à ce qui flotte à `middle` points du haut de l'écran : `light` tant que l'image de la scène est
 * dessous, `dark` dès que la page y passe. Un rendu par bascule, jamais par image. Pour l'heure du téléphone, et pour les
 * boutons de verre de l'en-tête : `<SkinProvider mode={ink === "light" ? "dark" : undefined}>` les fait passer en fondu.
 */
export function useInkUnder(scrollY: SharedValue<number>, middle: number): StatusInk {
  const edge = usePageEdge();
  const [ink, setInk] = useState<StatusInk>("dark");
  const shown = useSharedValue<StatusInk>("dark");
  useAnimatedReaction(() => statusInkAt(edge.value, scrollY.value, middle, shown.value), (next) => {
    if (next === shown.value) return;
    shown.value = next;
    runOnJS(setInk)(next);
  }, [edge, scrollY, middle]);
  return ink;
}
