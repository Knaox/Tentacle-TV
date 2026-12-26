import { useSyncExternalStore } from "react";
import { AccessibilityInfo, Platform } from "react-native";

/**
 * « Augmenter le contraste » (iOS), « Texte à contraste élevé » (Android) : la peau passe à ses encres d'au-dessus et ses
 * traits s'affirment (`strengthen`, `roles.ts`). Ni une page ni une pièce n'a rien à savoir.
 */
let strong = false;
const watchers = new Set<() => void>();
const say = (value: boolean) => {
  if (value === strong) return;
  strong = value;
  watchers.forEach((tell) => tell());
};

if (Platform.OS === "ios") {
  AccessibilityInfo.isDarkerSystemColorsEnabled().then(say, () => {});
  AccessibilityInfo.addEventListener("darkerSystemColorsChanged", say);
} else if (Platform.OS === "android") {
  AccessibilityInfo.isHighTextContrastEnabled().then(say, () => {});
  AccessibilityInfo.addEventListener("highTextContrastChanged", say);
}

export const strongContrast = (): boolean => strong;
/** Pour un essai, ou la galerie. */
export const setStrongContrast = say;

const watch = (tell: () => void) => { watchers.add(tell); return () => { watchers.delete(tell); }; };
export const useStrongContrast = (): boolean => useSyncExternalStore(watch, strongContrast);
