import { memo, useEffect, useState } from "react";
import { AccessibilityInfo, Platform, StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { BlurView } from "expo-blur";

import { useThemeMode } from "@/theme/appThemeContext";
import { getLiquidGlassModule } from "@/theme/liquidGlass";
import { useSkin } from "../theme";
import { useGlassTint } from "./glassTint";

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

/** Le flou d'avant iOS 26 : une seule mesure, pour une pièce de verre qui se dessine elle-même. */
export const GLASS_BLUR = { dark: 34, light: 42 } as const;
/** La lumière prise par le bord du haut, un demi-point : jamais un contour blanc. */
export const GLASS_LIGHT = { dark: "inset 0px 0.6px 0px 0px rgba(255, 255, 255, 0.26)", light: "inset 0px 0.6px 0px 0px rgba(255, 255, 255, 0.8)" } as const;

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
 * mêmes dimensions au point près : celle d'Apple sur iOS 26 ; un flou teinté sur iOS d'avant ; un aplat sur Android et
 * quand le système demande moins de transparence, avec le même liseré. Transparent, jamais violent : la teinte est celle
 * de la peau, et en clair il y en a assez pour lire sur n'importe quoi (`glassTint.ts`).
 *
 * Il n'existe que monté : une pièce cachée se démonte, elle ne se rend pas invisible. Jamais de verre sur du verre.
 */
export const Glass = memo(function Glass({ radius, weight = "control", interactive, style }: GlassProps) {
  const { styles, mode } = useSkin();
  const { liquidGlass } = useThemeMode();
  const opaque = useSolidGlass();
  const shape = [StyleSheet.absoluteFill, { borderRadius: radius }, style];
  const tint = weight === "bar" ? styles.fill.glassBar : styles.fill.glass;
  const film = useGlassTint(weight);

  const native = !opaque && liquidGlass.enabled ? getLiquidGlassModule() : null;
  if (native) {
    const { GlassView } = native;
    return (
      // `key` : monté en clair puis aussitôt passé au sombre, le verre d'Apple garderait sa première matière.
      <GlassView key={mode} pointerEvents="none" glassEffectStyle="regular" colorScheme={mode} isInteractive={interactive} style={[shape, st.clip]}>
        {/* Le verre d'Apple porte déjà sa lumière et son bord : la peau n'y ajoute que sa teinte. */}
        <Animated.View style={[StyleSheet.absoluteFill, { opacity: film.opacity }, styles.fill[film.role]]} />
      </GlassView>
    );
  }
  return (
    <View pointerEvents="none" style={[shape, st.clip]}>
      {opaque ? null : <BlurView intensity={GLASS_BLUR[mode]} tint={mode} style={StyleSheet.absoluteFill} />}
      <Animated.View style={[StyleSheet.absoluteFill, opaque ? styles.fill.glassSolid : mode === "dark" ? tint : [{ opacity: film.opacity }, styles.fill[film.role]]]} />
      <Animated.View style={[StyleSheet.absoluteFill, { borderRadius: radius }, st.edge, mode === "dark" ? st.lightDark : st.lightLight, styles.edge.rim2]} />
    </View>
  );
});

const st = StyleSheet.create({
  clip: { overflow: "hidden" },
  edge: { borderWidth: 0.6 },
  lightDark: { boxShadow: GLASS_LIGHT.dark },
  lightLight: { boxShadow: GLASS_LIGHT.light },
});
