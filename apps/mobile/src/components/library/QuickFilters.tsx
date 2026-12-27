/**
 * CE QU'IL RESTE À VOIR, d'un appui : « 612 non vus », « 4 en cours », « 9 favoris ». Les nombres de la bibliothèque sont ses
 * filtres. À la suite, ceux qu'on a posés dans « Trier et filtrer », qui se retirent d'un toucher.
 */
import { memo } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { WallFacts } from "@tentacle-tv/core/generated/WallFacts";
import type { Browse } from "@/components/filters/useBrowse";
import type { FilterChipWord } from "@/components/filters/useFilterWords";
import { useCounts } from "@/hooks/useCounts";
import { Chip, Icon, Press, TextLink, Txt, reach, useGutters, useSkin, type IconName } from "@/kit";

interface QuickFiltersProps {
  browse: Browse;
  facts: WallFacts | null;
  /** Les filtres posés, statut et favoris compris. */
  chips: readonly FilterChipWord[];
  onReset: () => void;
}

export const QUICK_HEIGHT = 36;

export const QuickFilters = memo(function QuickFilters({ browse, facts, chips, onReset }: QuickFiltersProps) {
  const { t } = useTranslation(["library", "common"]);
  const { counted } = useCounts();
  const { left, right } = useGutters();
  const { state, apply } = browse;
  const status = state?.statusFilter ?? null;
  const search = state?.search ?? "";
  const toggle = (value: string) => apply({ kind: "setStatusFilter", value: status === value ? null : value });
  const others = chips.filter((chip) => chip.key !== "status" && chip.key !== "favorite");
  const posed = others.length + (search ? 1 : 0) + (status ? 1 : 0) + (state?.isFavorite ? 1 : 0);
  return (
    <ScrollView
      horizontal showsHorizontalScrollIndicator={false} keyboardShouldPersistTaps="handled"
      style={[st.line, { marginLeft: -left, marginRight: -right }]} contentContainerStyle={[st.row, { paddingLeft: left, paddingRight: right }]}
    >
      {search ? <Posed icon="magnifying_glass-regular" label={search} onRemove={() => apply({ kind: "setSearch", value: "" })} /> : null}
      {others.map((chip) => <Posed key={chip.key} label={chip.label} onRemove={() => apply(chip.remove)} />)}
      {facts && (facts.unwatched > 0 || status === "IsUnplayed") ? <Chip on={status === "IsUnplayed"} onPress={() => toggle("IsUnplayed")}>{t("library:statUnwatched", counted(facts.unwatched))}</Chip> : null}
      {facts && (facts.resuming > 0 || status === "IsResumable") ? <Chip on={status === "IsResumable"} onPress={() => toggle("IsResumable")}>{t("library:statInProgress", counted(facts.resuming))}</Chip> : null}
      {facts && (facts.favorites > 0 || state?.isFavorite) ? <Chip on={state?.isFavorite ?? false} onPress={() => apply({ kind: "setIsFavorite", value: !state?.isFavorite })}>{t("library:statFavorites", counted(facts.favorites))}</Chip> : null}
      {posed > 1 || others.length > 0 ? <View style={st.reset}><TextLink onPress={onReset}>{t("common:resetFilters")}</TextLink></View> : null}
    </ScrollView>
  );
});

/** Un filtre posé : on le touche, il s'en va. */
function Posed({ label, icon, onRemove }: { label: string; icon?: IconName; onRemove: () => void }) {
  const { t } = useTranslation("common");
  const { styles } = useSkin();
  return (
    <Press label={t("removeFilterNamed", { name: label })} hitSlop={reach(QUICK_HEIGHT)} onPress={onRemove}>
      <Animated.View style={[st.chip, styles.fill.soft]}>
        {icon ? <Icon name={icon} size={14} tone="key" /> : null}
        <Txt kind="chip" tone="key" lines={1} style={st.text}>{label}</Txt>
        <Icon name="x-bold" size={11} tone="key" />
      </Animated.View>
    </Press>
  );
}

const st = StyleSheet.create({
  line: { flexGrow: 0, height: QUICK_HEIGHT },
  row: { gap: 8, alignItems: "center" },
  chip: { flexDirection: "row", alignItems: "center", gap: 8, height: QUICK_HEIGHT, maxWidth: 240, paddingLeft: 15, paddingRight: 12, borderRadius: QUICK_HEIGHT / 2 },
  text: { flexShrink: 1 },
  reset: { marginLeft: 4 },
});
