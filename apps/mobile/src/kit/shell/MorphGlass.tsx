/**
 * Le verre d'une pièce qui change de taille (la barre, la loupe, le mini-lecteur, la colonne, une feuille, un menu) : les mêmes
 * matières que `Glass` du kit, dont chaque couche suit la même transformation que sa pièce.
 */
import { memo, type ComponentType } from "react";
import { StyleSheet, type ViewProps } from "react-native";
import Animated, { type LinearTransition } from "react-native-reanimated";
import { BlurView } from "expo-blur";
import { getLiquidGlassModule } from "@/theme/liquidGlass";
import { useThemeMode } from "@/theme/appThemeContext";
import { GlassFilm } from "../components/GlassFilm";
import { GLASS_BLUR, GLASS_LIGHT, useSolidGlass } from "../components/Glass";
import { useSkin } from "../theme";
import { MORPH } from "./morph";

const AnimatedBlur = Animated.createAnimatedComponent(BlurView);
const native = getLiquidGlassModule();
const AnimatedLiquid = native ? Animated.createAnimatedComponent(native.GlassView as ComponentType<ViewProps>) : null;

interface MorphGlassProps {
  radius: number;
  /** `tall` : la colonne. `sheet`, `menu` : ce qui s'ouvre par-dessus une page. */
  weight?: "bar" | "tall" | "sheet" | "menu";
  /** La transition de sa pièce, à elle seule : sinon, celle de la barre. */
  layout?: LinearTransition;
}

export const MorphGlass = memo(function MorphGlass({ radius, weight = "bar", layout = MORPH }: MorphGlassProps) {
  const { styles, mode } = useSkin();
  const { liquidGlass } = useThemeMode();
  const solid = useSolidGlass();
  const laid = weight === "sheet" || weight === "menu";
  const shape = [StyleSheet.absoluteFill, { borderRadius: radius }, st.clip];

  if (!solid && AnimatedLiquid && liquidGlass.enabled) {
    const props = { glassEffectStyle: "regular", colorScheme: mode } as object;
    return (
      <>
        <AnimatedLiquid pointerEvents="none" layout={layout} style={shape} {...props} />
        <GlassFilm weight={weight} steady={weight !== "bar"} layout={layout} style={{ borderRadius: radius }} />
      </>
    );
  }
  return (
    <>
      {solid ? null : <AnimatedBlur pointerEvents="none" layout={layout} style={shape} intensity={GLASS_BLUR[mode]} tint={mode} />}
      {solid || (mode === "dark" && !laid)
        ? <Animated.View pointerEvents="none" layout={layout} style={[shape, solid ? (laid ? styles.fill.bg1 : styles.fill.glassSolid) : styles.fill.glassBar]} />
        : <GlassFilm weight={weight} steady={weight !== "bar"} layout={layout} style={{ borderRadius: radius }} />}
      <Animated.View pointerEvents="none" layout={layout} style={[shape, st.edge, { boxShadow: GLASS_LIGHT[mode] }, styles.edge.rim2]} />
    </>
  );
});

const st = StyleSheet.create({
  clip: { overflow: "hidden" },
  edge: { borderWidth: 0.6 },
});
