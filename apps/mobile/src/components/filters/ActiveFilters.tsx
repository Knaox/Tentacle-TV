/** Ce qui filtre en ce moment, en pastilles qu'on retire d'un toucher ; rien quand rien ne filtre. */
import { memo } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Icon, Press, TextLink, Txt, reach, useGutters, useSkin } from "@/kit";
import type { Browse } from "./useBrowse";
import type { FilterChipWord } from "./useFilterWords";

export const ActiveFilters = memo(function ActiveFilters({ chips, apply }: { chips: readonly FilterChipWord[]; apply: Browse["apply"] }) {
  const { t } = useTranslation("common");
  const { styles } = useSkin();
  const { left, right } = useGutters();
  if (chips.length === 0) return null;
  return (
    <ScrollView
      horizontal showsHorizontalScrollIndicator={false} keyboardShouldPersistTaps="handled"
      style={[st.line, { marginLeft: -left, marginRight: -right }]} contentContainerStyle={[st.row, { paddingLeft: left, paddingRight: right }]}
    >
      {chips.map((chip) => (
        <Press key={chip.key} label={t("removeFilterNamed", { name: chip.label })} hitSlop={reach(34)} onPress={() => apply(chip.remove)}>
          <Animated.View style={[st.chip, styles.fill.soft]}>
            <Txt kind="chip" tone="key" lines={1} style={st.text}>{chip.label}</Txt>
            <Icon name="x-bold" size={11} tone="key" />
          </Animated.View>
        </Press>
      ))}
      <View style={st.reset}><TextLink onPress={() => chips.forEach((chip) => apply(chip.remove))}>{t("resetFilters")}</TextLink></View>
    </ScrollView>
  );
});

const st = StyleSheet.create({
  line: { flexGrow: 0, marginBottom: 16 },
  row: { gap: 8, alignItems: "center" },
  chip: { flexDirection: "row", alignItems: "center", gap: 8, height: 34, maxWidth: 260, paddingLeft: 14, paddingRight: 12, borderRadius: 17 },
  text: { flexShrink: 1 },
  reset: { marginLeft: 6 },
});
