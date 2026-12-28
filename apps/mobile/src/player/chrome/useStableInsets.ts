import { useRef } from "react";
import { useWindowDimensions } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import type { SafeInsets } from "./chromeInsets";
import { stableTopInset } from "./statusBarPlan";

const NONE: SafeInsets = { top: 0, right: 0, bottom: 0, left: 0 };

/**
 * Les marges sûres, sans à-coup quand les barres du système paraissent ou s'en vont avec les commandes : sur chaque bord, la
 * plus grande vue dans l'orientation courante (cf. `stableTopInset`).
 */
export function useStableInsets(): SafeInsets {
  const insets = useSafeAreaInsets();
  const { width, height } = useWindowDimensions();
  const maxByOrientation = useRef<{ portrait: SafeInsets; landscape: SafeInsets }>({ portrait: NONE, landscape: NONE });
  const key = width > height ? "landscape" : "portrait";
  const seen = maxByOrientation.current[key];
  const value = {
    top: stableTopInset(seen.top, insets.top),
    right: stableTopInset(seen.right, insets.right),
    bottom: stableTopInset(seen.bottom, insets.bottom),
    left: stableTopInset(seen.left, insets.left),
  };
  maxByOrientation.current[key] = value;
  return value;
}
