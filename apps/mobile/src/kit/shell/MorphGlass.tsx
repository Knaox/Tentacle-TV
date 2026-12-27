/**
 * Le verre d'une pièce qui change de taille (la barre, la loupe, le mini-lecteur, la colonne) : les mêmes
 * matières que `Glass` du kit, dont chaque couche suit la même transformation que sa pièce.
 */
import { memo, type ComponentType } from "react";
import { StyleSheet, type ViewProps } from "react-native";
import Animated from "react-native-reanimated";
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
  /** `tall` : la colonne. */
  weight?: "bar" | "tall";
}

export const MorphGlass = memo(function MorphGlass({ radius, weight = "bar" }: MorphGlassProps) {
  const { styles, mode } = useSkin();
  const { liquidGlass } = useThemeMode();
  const solid = useSolidGlass();
  const shape = [StyleSheet.absoluteFill, { borderRadius: radius }, st.clip];

  if (!solid && AnimatedLiquid && liquidGlass.enabled) {
    const props = { glassEffectStyle: "regular", colorScheme: mode } as object;
    return (
      <>
        <AnimatedLiquid pointerEvents="none" layout={MORPH} style={shape} {...props} />
        <GlassFilm weight={weight} steady={weight === "tall"} layout={MORPH} style={{ borderRadius: radius }} />
      </>
    );
  }
  return (
    <>
      {solid ? null : <AnimatedBlur pointerEvents="none" layout={MORPH} style={shape} intensity={GLASS_BLUR[mode]} tint={mode} />}
      {solid || mode === "dark"
        ? <Animated.View pointerEvents="none" layout={MORPH} style={[shape, solid ? styles.fill.glassSolid : styles.fill.glassBar]} />
        : <GlassFilm weight={weight} steady={weight === "tall"} layout={MORPH} style={{ borderRadius: radius }} />}
      <Animated.View pointerEvents="none" layout={MORPH} style={[shape, st.edge, { boxShadow: GLASS_LIGHT[mode] }, styles.edge.rim2]} />
    </>
  );
});

const st = StyleSheet.create({
  clip: { overflow: "hidden" },
  edge: { borderWidth: 0.6 },
});
