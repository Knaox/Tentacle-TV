/**
 * LES PETITES BOUCLES SANS FIN, animées par le système : les barres du titre en cours, le point d'un transfert. Pilotées par
 * l'app, elles la réveillaient soixante fois par seconde, aussi longtemps que la musique joue ou qu'un film arrive.
 * `null` : ce binaire ne les a pas ; l'appelant dessine alors les siennes, immobiles. Et ce que le téléphone dit de sa batterie.
 */
import type { ComponentType } from "react";
import type { ProcessedColorValue, StyleProp, ViewStyle } from "react-native";
import { NativeModule, requireNativeView, requireOptionalNativeModule } from "expo";

interface LoopProps {
  /** `processColor(…)` : la couleur telle que les deux systèmes la lisent. */
  tint: ProcessedColorValue | null | undefined;
  style?: StyleProp<ViewStyle>;
}

/** `dance` : elles montent et descendent ; `rest` : elles se posent ; `still` : posées, sans mouvement. */
export type BarsMotion = "dance" | "rest" | "still";

declare class CalmLoopsNative extends NativeModule<{ onPowerSaver: (event: { on: boolean }) => void }> {
  isPowerSaving(): boolean;
}
const native = requireOptionalNativeModule<CalmLoopsNative>("CalmLoops");
const here = native !== null;

/** Le téléphone économise sa batterie (« Économie d'énergie » d'iOS, « Économiseur de batterie » d'Android). */
export const isPowerSaving = (): boolean => native?.isPowerSaving() ?? false;
export function onPowerSaver(tell: (on: boolean) => void): () => void {
  const watch = native?.addListener("onPowerSaver", ({ on }) => tell(on));
  return () => watch?.remove();
}

export const LoopBars: ComponentType<LoopProps & { motion: BarsMotion }> | null = here ? requireNativeView("CalmLoops", "LoopBarsView") : null;
export const LoopDot: ComponentType<LoopProps & { beating: boolean }> | null = here ? requireNativeView("CalmLoops", "LoopDotView") : null;
