import { memo, useLayoutEffect } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, withDelay, withSpring } from "react-native-reanimated";
import { TV_MOTION, alpha } from "@tentacle-tv/theme";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { useCalm } from "../../motion/calm";
import { MOTION_ENABLED, springOf } from "../../motion/motion";
import { RENDER } from "../../render/renderProfile";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { codeGroups } from "./readable";
import { READABLE } from "../../text/readable";

/**
 * Le code en clair, au bout de son bandeau : six chiffres en deux groupes, huit
 * signes plus petits. Un nouveau code : chaque signe monte à sa place, l'un
 * après l'autre (Apple TV). Sans code : il se prépare (`pending`), ou il n'y en
 * a pas.
 */
export const CodeDigits = memo(function CodeDigits({ code, pending, faded }: { code: string | null; pending: boolean; faded: boolean }) {
  const skin = useSkin();
  if (code === null) return pending ? <ActivitySpinner color={skin.ink2} /> : null;
  const size = code.length > 7 ? 58 : 76;
  // Expiré, il s'éteint : la couleur de chaque signe, pas une opacité posée sur le groupe.
  const color = faded ? alpha(skin.ink, 0.4) : skin.ink;
  let rank = 0;
  return (
    <View key={code} {...READABLE} accessibilityLabel={code.split("").join(" ")} style={[styles.code, size < 70 ? styles.eight : null]}>
      {codeGroups(code).map((group, at) => (
        <View key={at} style={styles.group}>
          {group.split("").map((sign, i) => <Sign key={i} sign={sign} rank={rank++} size={size} color={color} />)}
        </View>
      ))}
    </View>
  );
});

/** La chasse d'un chiffre, en corps. */
const DIGIT = 33 / 76;
const SPRING = springOf(TV_MOTION.spring.page);

function Sign({ sign, rank, size, color }: { sign: string; rank: number; size: number; color: string }) {
  const still = useCalm() || !MOTION_ENABLED || !RENDER.travel;
  const p = useSharedValue(still ? 1 : 0);
  useLayoutEffect(() => {
    if (!still) p.value = withDelay(rank * 30, withSpring(1, SPRING));
    // Une seule arrivée : au montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const rise = useAnimatedStyle(() => ({ opacity: Math.min(1, p.value), transform: [{ translateY: 40 * (1 - p.value) }] }));
  const box = Math.round(size * 1.2);
  // Un chiffre occupe toujours la même place : un code qui change ne fait rien bouger à côté.
  const place = /\d/.test(sign) ? { width: size * DIGIT, alignItems: "center" as const } : null;
  return (
    <Animated.View needsOffscreenAlphaCompositing={false} style={[place, rise]}>
      <Text style={[size >= 70 ? styles.large : styles.long, { fontSize: size, lineHeight: box, marginVertical: (size - box) / 2, color }]} allowFontScaling={false}>{sign}</Text>
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  // Vingt-deux points entre les groupes : l'espace de l'artefact et ses deux jours.
  code: { flexDirection: "row", gap: 22 },
  group: { flexDirection: "row", gap: 2 },
  // Le blanc que la dernière lettre porte à sa droite.
  eight: { marginRight: -2, marginTop: -1, marginBottom: 1 },
  large: fonts.display,
  long: fonts.displayMid,
});
