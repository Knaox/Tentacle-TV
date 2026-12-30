import { memo, useLayoutEffect } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue, withDelay, withSpring } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { MOTION_ENABLED, springOf } from "../../motion/motion";
import { FOCUS_SCALES } from "../../render/focusScale";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { codeGroups } from "./readable";

/**
 * Le code en clair, au bout de son bandeau : six chiffres en deux groupes, huit
 * signes plus petits. Un nouveau code : chaque signe monte à sa place, l'un
 * après l'autre (Apple TV). `null` : il se prépare.
 */
export const CodeDigits = memo(function CodeDigits({ code, faded }: { code: string | null; faded: boolean }) {
  const skin = useSkin();
  if (code === null) return <ActivitySpinner color={skin.ink2} />;
  const size = code.length > 7 ? 58 : 76;
  let rank = 0;
  return (
    <View key={code} accessible accessibilityLabel={code.split("").join(" ")} style={[styles.code, faded ? styles.faded : null]}>
      {codeGroups(code).map((group, at) => (
        <View key={at} style={styles.group}>
          {group.split("").map((sign, i) => <Sign key={i} sign={sign} rank={rank++} size={size} color={skin.ink} />)}
        </View>
      ))}
    </View>
  );
});

const SPRING = springOf(TV_MOTION.spring.scroll);

function Sign({ sign, rank, size, color }: { sign: string; rank: number; size: number; color: string }) {
  const still = useReducedMotion() || !MOTION_ENABLED || !FOCUS_SCALES;
  const p = useSharedValue(still ? 1 : 0);
  useLayoutEffect(() => {
    if (!still) p.value = withDelay(rank * 30, withSpring(1, SPRING));
    // Une seule arrivée : au montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const rise = useAnimatedStyle(() => ({ opacity: Math.min(1, p.value), transform: [{ translateY: 40 * (1 - p.value) }] }));
  const box = Math.round(size * 1.2);
  return (
    <Animated.View style={rise}>
      <Text style={[size >= 70 ? styles.large : styles.long, { fontSize: size, lineHeight: box, marginVertical: (size - box) / 2, color }]} allowFontScaling={false}>{sign}</Text>
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  // Vingt-deux points entre les groupes : l'espace de l'artefact et ses deux jours.
  code: { flexDirection: "row", gap: 22 },
  group: { flexDirection: "row", gap: 2 },
  faded: { opacity: 0.4 },
  large: { ...fonts.display, fontVariant: ["tabular-nums"] },
  long: { ...fonts.displayMid, fontVariant: ["tabular-nums"] },
});
