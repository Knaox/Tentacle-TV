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
import { GLASS_BLUR, useSolidGlass } from "../components/Glass";
import { useSkin } from "../theme";
import { MORPH } from "./morph";

const AnimatedBlur = Animated.createAnimatedComponent(BlurView);
const native = getLiquidGlassModule();
const AnimatedLiquid = native ? Animated.createAnimatedComponent(native.GlassView as ComponentType<ViewProps>) : null;

export const MorphGlass = memo(function MorphGlass({ radius }: { radius: number }) {
  const { styles, mode } = useSkin();
  const { liquidGlass } = useThemeMode();
  const solid = useSolidGlass();
  const shape = [StyleSheet.absoluteFill, { borderRadius: radius }, st.clip];

  if (solid) return <Animated.View pointerEvents="none" layout={MORPH} style={[shape, st.edge, styles.fill.glassSolid, styles.edge.rim2]} />;
  if (AnimatedLiquid && liquidGlass.enabled) {
    const props = { glassEffectStyle: "regular", colorScheme: mode } as object;
    return (
      <>
        <AnimatedLiquid pointerEvents="none" layout={MORPH} style={shape} {...props} />
        <Animated.View pointerEvents="none" layout={MORPH} style={[shape, st.whisper, styles.fill.glassBar]} />
      </>
    );
  }
  return (
    <>
      <AnimatedBlur
        pointerEvents="none" layout={MORPH} style={shape}
        intensity={GLASS_BLUR[mode]} tint={mode} experimentalBlurMethod="dimezisBlurView" blurReductionFactor={GLASS_BLUR.reduction}
      />
      <Animated.View pointerEvents="none" layout={MORPH} style={[shape, styles.fill.glassBar]} />
      <Animated.View pointerEvents="none" layout={MORPH} style={[shape, st.edge, styles.edge.rim2]} />
    </>
  );
});

const st = StyleSheet.create({
  clip: { overflow: "hidden" },
  whisper: { opacity: 0.45 },
  edge: { borderWidth: 0.6 },
});
