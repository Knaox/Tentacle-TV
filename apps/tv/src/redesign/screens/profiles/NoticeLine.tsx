import { memo } from "react";
import { StyleSheet, Text, View, type StyleProp, type ViewStyle } from "react-native";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts } from "../../theme/tokens";
import { raised } from "../shared/typeset";

/**
 * La phrase sous le titre d'une page de la famille : ce que la page dit
 * d'elle-même, ou ce que le dernier geste a donné — à la même place, la page
 * ne saute pas.
 */
export const NoticeLine = memo(function NoticeLine({ notice, idle, lines = 1, style }: {
  notice: { text: string; tone: "success" | "error" | "progress" } | null;
  idle: string;
  lines?: number;
  style?: StyleProp<ViewStyle>;
}) {
  const skin = useSkin();
  const color = notice?.tone === "error" ? colors.warningFg : notice?.tone === "success" ? colors.successFg : skin.ink2;
  return (
    <View style={[lines === 1 ? styles.single : null, style]}>
      <Text style={[styles.line, { color }]} numberOfLines={lines} accessibilityLiveRegion="polite">{notice?.text ?? idle}</Text>
    </View>
  );
});

const LINE = 39.76;

const styles = StyleSheet.create({
  single: { height: LINE },
  line: raised({ ...fonts.medium, fontSize: 28, lineHeight: LINE }),
});
