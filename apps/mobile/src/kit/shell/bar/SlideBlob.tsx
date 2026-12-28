/** La bulle pendant qu'on glisse : elle suit le doigt, prend la largeur de l'onglet qu'elle couvre, et se gonfle un peu, tenue. */
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { LIT_PILL, SOLID_COVER } from "../../components/measures";
import { useSkin } from "../../theme";
import { BAR, widthAt } from "../barGeometry";
import type { BarSlide } from "./useBarSlide";

const SWELL = 0.05;

export function SlideBlob({ slide: { at, held, lane } }: { slide: BarSlide }) {
  const { styles, mode } = useSkin();
  const move = useAnimatedStyle(() => {
    const width = widthAt(at.value, lane.value);
    return { width, transform: [{ translateX: at.value - width / 2 }, { scale: 1 + SWELL * held.value }] };
  });
  return (
    <Animated.View pointerEvents="none" style={[st.blob, move]}>
      {mode === "light" ? <Animated.View style={[StyleSheet.absoluteFill, st.round, { opacity: LIT_PILL / SOLID_COVER }, styles.fill.glassSolid]} /> : null}
      <Animated.View style={[StyleSheet.absoluteFill, st.round, styles.fill.fill2]} />
    </Animated.View>
  );
}

const st = StyleSheet.create({
  blob: { position: "absolute", left: 0, top: BAR.inset, height: BAR.height - 2 * BAR.inset },
  round: { borderRadius: BAR.height / 2 - BAR.inset },
});
