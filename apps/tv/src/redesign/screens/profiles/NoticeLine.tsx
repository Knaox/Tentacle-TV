import { memo } from "react";
import { StyleSheet, Text, type StyleProp, type TextStyle } from "react-native";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts } from "../../theme/tokens";

/**
 * La phrase sous le titre d'une page de la famille : ce que la page dit
 * d'elle-même, ou ce que le dernier geste a donné — à la même place, la page
 * ne saute pas.
 */
export const NoticeLine = memo(function NoticeLine({ notice, idle, lines = 1, style }: {
  notice: { text: string; tone: "success" | "error" | "progress" } | null;
  idle: string;
  lines?: number;
  style?: StyleProp<TextStyle>;
}) {
  const skin = useSkin();
  const color = notice?.tone === "error" ? colors.warningFg : notice?.tone === "success" ? colors.successFg : skin.ink2;
  return <Text style={[styles.line, { color }, style]} numberOfLines={lines} accessibilityLiveRegion="polite">{notice?.text ?? idle}</Text>;
});

const styles = StyleSheet.create({
  line: { ...fonts.medium, fontSize: 28, lineHeight: 39.76 },
});
