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
import { GLASS_BLUR, GLASS_LIGHT, useSolidGlass } from "../components/Glass";
import { useSkin } from "../theme";
import { MORPH } from "./morph";

const AnimatedBlur = Animated.createAnimatedComponent(BlurView);
const native = getLiquidGlassModule();
const AnimatedLiquid = native ? Animated.createAnimatedComponent(native.GlassView as ComponentType<ViewProps>) : null;

interface MorphGlassProps {
  radius: number;
  /** Une pièce haute (la colonne), posée à la fois sur l'image et sur la page : en clair, un seul ton de haut en bas. */
  even?: boolean;
}

export const MorphGlass = memo(function MorphGlass({ radius, even }: MorphGlassProps) {
  const { styles, mode } = useSkin();
  const { liquidGlass } = useThemeMode();
  const solid = useSolidGlass();
  const shape = [StyleSheet.absoluteFill, { borderRadius: radius }, st.clip];

  if (!solid && AnimatedLiquid && liquidGlass.enabled) {
    const one = even && mode === "light";
    const props = { glassEffectStyle: "regular", colorScheme: mode } as object;
    return (
      <>
        <AnimatedLiquid pointerEvents="none" layout={MORPH} style={shape} {...props} />
        <Animated.View pointerEvents="none" layout={MORPH} style={[shape, one ? st.even : st.whisper, one ? styles.fill.glassSolid : styles.fill.glassBar]} />
      </>
    );
  }
  return (
    <>
      {solid ? null : <AnimatedBlur pointerEvents="none" layout={MORPH} style={shape} intensity={GLASS_BLUR[mode]} tint={mode} />}
      <Animated.View pointerEvents="none" layout={MORPH} style={[shape, solid ? styles.fill.glassSolid : styles.fill.glassBar]} />
      <Animated.View pointerEvents="none" layout={MORPH} style={[shape, st.edge, { boxShadow: GLASS_LIGHT[mode] }, styles.edge.rim2]} />
    </>
  );
});

const st = StyleSheet.create({
  clip: { overflow: "hidden" },
  whisper: { opacity: 0.45 },
  even: { opacity: 0.88 },
  edge: { borderWidth: 0.6 },
});
