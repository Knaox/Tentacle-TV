/**
 * Le filet d'avancement du mini-lecteur : il avance d'un point à la fois, à la position que dit le son — jamais une
 * animation continue. Rien quand on ne le voit pas (app derrière, « À l'écoute » par-dessus).
 */
import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { useSkin } from "@/kit";
import { useAppActive } from "./ambient/useAppActive";
import { filledPoints } from "./positionTicks";
import { useMusicPosition } from "./useMusic";

export const PlayedLine = memo(function PlayedLine({ width, style }: { width: number; style?: StyleProp<ViewStyle> }) {
  const { styles } = useSkin();
  const filled = useMusicPosition(useAppActive(), (position) => filledPoints(position, width));
  return (
    <View pointerEvents="none" style={[st.track, style, { width }]}>
      <Animated.View style={[st.fill, { width, transform: [{ scaleX: width > 0 ? filled / width : 0 }] }, styles.fill.key]} />
    </View>
  );
});

const st = StyleSheet.create({
  track: { position: "absolute", bottom: 0, height: 2, overflow: "hidden" },
  fill: { height: 2, transformOrigin: "left" },
});
