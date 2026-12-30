import { memo, type ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { useSkin } from "../skin/SkinProvider";
import { alpha } from "../skin/skin";
import { effectOff } from "../render/measuredEffects";
import { useGlassRendering } from "./liquidGlassMode";
import { NativeGlassView } from "./nativeGlass";

// Interrupteur de MESURE (lot Lite) : l'app de mesure seulement, jamais l'app livrée.
const GLASS_OFF = effectOff("glass");

/**
 * LA surface qui se pose par-dessus une page — une seule brique.
 *
 * - `regular` (la barre), `strong` (un volet, une feuille) : sur tvOS 26,
 *   Liquid Glass demandé, le verre NATIF (`UIGlassEffect`, vue
 *   `TentacleGlassView`), voilé de la couleur de la peau, à la force exacte de
 *   l'artefact, pour que le texte tienne sur n'importe quelle image. Le ton
 *   natif est toujours `regular` : `strong` y ajoute du noir, et le panneau
 *   perdait les couleurs de la page. Partout ailleurs — Android TV, tvOS
 *   plus ancien, réglage coupé — un panneau OPAQUE, le `bg1` de la peau :
 *   rien ne floute, rien ne se lit au travers.
 * - `clear` (un bouton, une pastille au repos) : jamais du verre, le
 *   remplissage léger de la peau.
 *
 * Aucune ombre, aucun reflet dessiné. Le verre natif, mesuré au banc
 * (`docs/TV-REFONTE.md`, « Le verre natif ») : rien à l'arrêt, rien sous une
 * opacité 0 ; il se paie quand ce qu'il couvre BOUGE.
 */

export type GlassTone = "regular" | "strong" | "clear";

export interface GlassSurfaceProps {
  radius: number;
  tone?: GlassTone;
  /** Sans effet : l'ombre d'avant. Reste accepté pour les appels d'avant. */
  elevated?: boolean;
  /**
   * 1 → 0 : l'aplat qui tient lieu de verre tant que la surface n'est pas ENTIÈRE à l'écran. Un verre à demi sorti
   * change de taille à chaque image, et chaque taille demande une surface neuve au rendu (17 en 4K pour un volet).
   */
  cover?: SharedValue<number>;
  style?: StyleProp<ViewStyle>;
  children?: ReactNode;
}

/** Le voile de la peau posé SUR le verre natif, par ton (`.rail::before`, `.volet`). */
const TINT: Record<Exclude<GlassTone, "clear">, number> = { regular: 0.62, strong: 0.66 };

/** Ce que le verre montrerait, sans lui : la page sous son voile, à peu près. */
const STAND_IN = "#0b0714";

function CoveredGlass({ radius, cover }: { radius: number; cover: SharedValue<number> }) {
  // Éteint sous l'aplat, allumé d'un coup dès qu'il commence à partir : le verre n'est jamais à demi transparent.
  const lit = useAnimatedStyle(() => ({ opacity: cover.value < 1 ? 1 : 0 }));
  const leaving = useAnimatedStyle(() => ({ opacity: cover.value }));
  return (
    <>
      <Animated.View style={[StyleSheet.absoluteFill, lit]}>
        <NativeGlass radius={radius} />
      </Animated.View>
      <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.standIn, { borderRadius: radius }, leaving]} />
    </>
  );
}

const NativeGlass = ({ radius }: { radius: number }) =>
  NativeGlassView ? <NativeGlassView radius={radius} tone="regular" style={StyleSheet.absoluteFill} /> : null;

export const GlassSurface = memo(function GlassSurface({ radius, tone = "regular", cover, style, children }: GlassSurfaceProps) {
  const rendering = useGlassRendering();
  const skin = useSkin();
  const round = { borderRadius: radius };
  if (tone === "clear") return <View style={[round, { backgroundColor: skin.fill2 }, style]}>{children}</View>;
  if (rendering === "native" && NativeGlassView && !GLASS_OFF) {
    return (
      <View style={[round, style]}>
        {cover ? <CoveredGlass radius={radius} cover={cover} /> : <NativeGlass radius={radius} />}
        <View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.rim, round, { backgroundColor: alpha(skin.pane, TINT[tone]) }]} />
        {children}
      </View>
    );
  }
  return <View style={[round, { backgroundColor: skin.bg1 }, style]}>{children}</View>;
});

const styles = StyleSheet.create({
  standIn: { backgroundColor: STAND_IN },
  // Le liseré de l'artefact : un cheveu de lumière au bord, plus vif en haut.
  rim: { borderWidth: 1, borderColor: "rgba(255, 255, 255, 0.1)", borderTopColor: "rgba(255, 255, 255, 0.36)" },
});
