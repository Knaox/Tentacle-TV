import { memo, useEffect, useState } from "react";
import { AccessibilityInfo, Platform, StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { BlurView } from "expo-blur";

import { useThemeMode } from "@/theme/appThemeContext";
import { getLiquidGlassModule } from "@/theme/liquidGlass";
import { useSkin } from "../theme";

/**
 * Le verre plein : le réglage du système « Réduire la transparence », et Android toujours. Là, le flou d'`expo-blur`
 * (`dimezisBlurView`) redessine tout l'écran par logiciel avant chaque image, et FERMAIT l'app quand les écrans bougent
 * (trois plantages en vingt minutes d'essai : `PreDrawBlurController.updateBlur`, `BlurView.draw`).
 */
let solid = Platform.OS === "android";
const watchers = new Set<(value: boolean) => void>();
const say = (value: boolean) => { solid = value; watchers.forEach((tell) => tell(value)); };
if (Platform.OS === "ios") {
  AccessibilityInfo.isReduceTransparencyEnabled().then(say, () => {});
  AccessibilityInfo.addEventListener("reduceTransparencyChanged", say);
}

/** Vrai : le système demande moins de transparence, le verre se peint en aplat (`styles.fill.glassSolid`). */
export function useSolidGlass(): boolean {
  const [value, setValue] = useState(solid);
  useEffect(() => {
    setValue(solid);
    watchers.add(setValue);
    return () => { watchers.delete(setValue); };
  }, []);
  return value;
}

/** Le flou d'avant iOS 26 et d'Android : une seule mesure, pour une pièce de verre qui se dessine elle-même. */
export const GLASS_BLUR = { dark: 34, light: 42, reduction: 4 } as const;

export interface GlassProps {
  radius: number;
  /** `control` : un bouton, une puce, un avis. `bar` : la barre du bas, la colonne — un peu plus de matière. */
  weight?: "control" | "bar";
  /** Le verre d'Apple réagit au doigt : pour ce qui s'appuie. */
  interactive?: boolean;
  style?: StyleProp<ViewStyle>;
}

/**
 * LE VERRE : un FOND, à poser en premier dans une pièce (il en prend la taille, jamais l'inverse). Trois matières, les
 * mêmes dimensions au point près : celle d'Apple sur iOS 26 ; un flou teinté sur iOS d'avant et Android ; un aplat quand
 * le système demande moins de transparence. Transparent, jamais violent : la teinte est celle de la peau.
 *
 * Il n'existe que monté : une pièce cachée se démonte, elle ne se rend pas invisible. Jamais de verre sur du verre.
 */
export const Glass = memo(function Glass({ radius, weight = "control", interactive, style }: GlassProps) {
  const { styles, mode } = useSkin();
  const { liquidGlass } = useThemeMode();
  const opaque = useSolidGlass();
  const shape = [StyleSheet.absoluteFill, { borderRadius: radius }, style];
  const tint = weight === "bar" ? styles.fill.glassBar : styles.fill.glass;

  if (opaque) return <Animated.View pointerEvents="none" style={[shape, styles.fill.glassSolid]} />;

  const native = liquidGlass.enabled ? getLiquidGlassModule() : null;
  if (native) {
    const { GlassView } = native;
    return (
      <GlassView pointerEvents="none" glassEffectStyle="regular" colorScheme={mode} isInteractive={interactive} style={[shape, st.clip]}>
        {/* Le verre d'Apple porte déjà sa lumière et son bord : la peau n'y ajoute qu'un soupçon de sa teinte. */}
        <Animated.View style={[StyleSheet.absoluteFill, st.whisper, tint]} />
      </GlassView>
    );
  }
  return (
    <View pointerEvents="none" style={[shape, st.clip]}>
      <BlurView intensity={GLASS_BLUR[mode]} tint={mode} experimentalBlurMethod="dimezisBlurView" blurReductionFactor={GLASS_BLUR.reduction} style={StyleSheet.absoluteFill} />
      <Animated.View style={[StyleSheet.absoluteFill, tint]} />
      <Animated.View style={[StyleSheet.absoluteFill, { borderRadius: radius }, st.edge, mode === "dark" ? st.lightDark : st.lightLight, styles.edge.rim2]} />
    </View>
  );
});

const st = StyleSheet.create({
  clip: { overflow: "hidden" },
  whisper: { opacity: 0.45 },
  edge: { borderWidth: 0.6 },
  // La lumière prise par le bord du haut, un demi-point : jamais un contour blanc.
  lightDark: { boxShadow: "inset 0px 0.6px 0px 0px rgba(255, 255, 255, 0.26)" },
  lightLight: { boxShadow: "inset 0px 0.6px 0px 0px rgba(255, 255, 255, 0.8)" },
});
