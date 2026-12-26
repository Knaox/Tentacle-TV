import { memo, useEffect } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, withTiming } from "react-native-reanimated";
import Svg, { Circle, Path } from "react-native-svg";
import { TentacleLogo } from "@/components/TentacleLogo";

/** La peau du dôme sous les yeux, et l'encre du visage : celles du dessin (`tentacleArt.generated`). */
const DOME = "#b35cf0";
const INK = "#241040";

/**
 * La mascotte des écrans d'entrée. Elle ferme les yeux pendant qu'on tape un mot de passe : deux paupières posées
 * sur le logo, dans son repère de 240, sans rien redessiner de lui. Un dessin d'ambiance : VoiceOver l'ignore.
 */
export const GateMascot = memo(function GateMascot({ size, shy }: { size: number; shy: boolean }) {
  const closed = useSharedValue(0);
  useEffect(() => {
    closed.value = withTiming(shy ? 1 : 0, { duration: 160 });
  }, [closed, shy]);
  const lids = useAnimatedStyle(() => ({ opacity: closed.value }));
  return (
    <View style={{ width: size, height: size }} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      <TentacleLogo size={size} />
      <Animated.View style={[StyleSheet.absoluteFill, lids]} pointerEvents="none">
        <Svg width={size} height={size} viewBox="0 0 240 240">
          <Circle cx={99} cy={82} r={16} fill={DOME} />
          <Circle cx={141} cy={82} r={16} fill={DOME} />
          <Path d="M87 85q12 9 24 0M129 85q12 9 24 0" stroke={INK} strokeWidth={3.4} strokeLinecap="round" fill="none" />
        </Svg>
      </Animated.View>
    </View>
  );
});
