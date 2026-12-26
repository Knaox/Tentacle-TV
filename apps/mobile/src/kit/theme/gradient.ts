import { Platform } from "react-native";
import { processColor } from "react-native-reanimated";

import { toCss } from "./mix";

/**
 * Un dégradé dont les COULEURS changent sur le fil d'interface. iOS : la vue d'`expo-linear-gradient`, par ses props.
 * Android : cette vue ne reçoit rien de Reanimated (les couleurs restaient celles du montage) ; c'est le fond d'une vue
 * ordinaire qui le peint (`experimental_backgroundImage`). Mêmes arrêts, même angle.
 */
export const PAINTS_BACKGROUND = Platform.OS === "android";

const percent = (part: number) => {
  "worklet";
  return `${Math.round(part * 1000) / 10}%`;
};

/**
 * Ce que rend le style (Android) ou les props (iOS) animés d'un dégradé. `degrees` est l'angle du CSS : 180 descend,
 * 90 va vers la droite. Côté JavaScript (le premier rendu), React Native attend des couleurs écrites et les traite
 * lui-même ; sur le fil d'interface, il faut lui donner ce qu'il aurait rendu.
 */
export function gradientOf(colors: number[], at: readonly number[], degrees: number): Record<string, unknown> {
  "worklet";
  if (!PAINTS_BACKGROUND) return { colors: _WORKLET ? colors.map((color) => processColor(color)) : colors.map(toCss) };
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
