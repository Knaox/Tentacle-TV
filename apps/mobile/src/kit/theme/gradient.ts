import { processColor } from "react-native-reanimated";

import { toCss } from "./mix";

const percent = (part: number) => {
  "worklet";
  return `${Math.round(part * 1000) / 10}%`;
};

/**
 * Un dégradé dont les COULEURS changent sur le fil d'interface : le fond d'une vue ordinaire (`experimental_backgroundImage`),
 * peint par la carte graphique. La vue d'`expo-linear-gradient` n'en reçoit rien sur Android ; sur iOS, Reanimated la
 * faisait repeindre par le processeur à chaque image d'une liste qui défile (la moitié du temps du fil d'interface).
 *
 * `degrees` est l'angle du CSS : 180 descend, 90 va vers la droite. Côté JavaScript (le premier rendu), React Native attend
 * des couleurs écrites et les traite lui-même ; sur le fil d'interface, il faut lui donner ce qu'il aurait rendu.
 */
export function gradientOf(colors: number[], at: readonly number[], degrees: number): Record<string, unknown> {
  "worklet";
  if (!_WORKLET) {
    const colorStops = colors.map((color, i) => ({ color: toCss(color), positions: [percent(at[i])] }));
    return { experimental_backgroundImage: [{ type: "linear-gradient", direction: `${degrees}deg`, colorStops }] };
  }
  const colorStops = colors.map((color, i) => ({ color: processColor(color), position: percent(at[i]) }));
  return { experimental_backgroundImage: [{ type: "linear-gradient", direction: { type: "angle", value: degrees }, colorStops }] };
}

/** Le geste principal : cinq arrêts réguliers, un rien incliné. */
export const ACTION_AT_PARTS = [0, 0.25, 0.5, 0.75, 1] as const;
export const ACTION_DEGREES = 100;
