import { memo } from "react";
import { StyleSheet, Text } from "react-native";
import { colors, text } from "../../theme/tokens";
import type { ManageNotice } from "./manageTypes";

/**
 * La ligne sous le titre d'une page de la gestion : ce que la page dit
 * d'elle-même, ou ce que le dernier geste a donné — à la même place, la page
 * ne saute pas.
 */
export const NoticeLine = memo(function NoticeLine({ notice, idle }: { notice: ManageNotice | null; idle: string }) {
  const color = notice ? (notice.tone === "error" ? colors.warningFg : colors.successFg) : colors.textSecondary;
  return (
    <Text style={[styles.line, { color }]} numberOfLines={1} accessibilityLiveRegion="polite">{notice?.text ?? idle}</Text>
  );
});

const styles = StyleSheet.create({
  line: { ...text.body, marginTop: 14 },
});
