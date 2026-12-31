import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { LIST_ROW } from "../../list/ListRow";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { READABLE } from "../../text/readable";

/**
 * La même ligne que `ListRow`, SANS focus : ce qui se lit sans se choisir — le
 * propriétaire de la famille, un compte déjà dans une autre. Le focus la saute.
 */
export const StaticRow = memo(function StaticRow({ leading, title, note, value, quiet = false }: {
  leading?: ReactNode;
  title: string;
  note?: string;
  value?: string;
  /** En retrait : ce qui ne peut pas être choisi. */
  quiet?: boolean;
}) {
  const skin = useSkin();
  return (
    <View
      {...READABLE}
      accessibilityLabel={[title, note, value].filter(Boolean).join(", ")}
      needsOffscreenAlphaCompositing={false}
      style={[styles.row, quiet ? styles.quiet : null]}
    >
      {leading}
      <View style={styles.texts}>
        <Text style={[styles.title, { color: skin.ink }]} numberOfLines={1}>{title}</Text>
        {note ? <Text style={[styles.note, { color: skin.ink3 }]} numberOfLines={1}>{note}</Text> : null}
      </View>
      {value ? <Text style={[styles.value, { color: skin.ink2 }]} numberOfLines={1}>{value}</Text> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  row: {
    flexDirection: "row",
    alignItems: "center",
    gap: 22,
    minHeight: LIST_ROW.minHeight,
    paddingVertical: 14,
    paddingHorizontal: LIST_ROW.padX,
  },
  quiet: { opacity: 0.5 },
  texts: { flex: 1 },
  title: { ...fonts.semibold, fontSize: 28, lineHeight: 39.76 },
  note: { ...fonts.medium, fontSize: 23, lineHeight: 31.05, marginTop: 2 },
  value: { ...fonts.semibold, fontSize: 25, lineHeight: 35.5 },
});
