/** Octave mobile — où en est « Enrichir » : ce qu'il propose, ce qu'il prépare, et de quoi en demander d'autres. Éteint : rien. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OctaveListEnrich } from "@tentacle-tv/core/generated/octave/OctaveListEnrich";
import { Icon, Panel, RoundButton, Txt } from "@/kit";

interface Props { state: OctaveListEnrich; busy: boolean; failed: boolean; onRefresh: () => void }

export const EnrichBar = memo(function EnrichBar({ state: { enabled, preparing, count, keepAfterPlays }, busy, failed, onRefresh }: Props) {
  const { t } = useTranslation("music");
  if (!enabled) return null;
  const said = preparing ? t("suggestions.enrich.preparing")
    : failed ? t("suggestions.enrich.failed")
    : count === 0 ? t("suggestions.enrich.empty")
    : keepAfterPlays !== null ? t("suggestions.enrich.keptAfter", { count: keepAfterPlays }) : t("suggestions.enrich.hint");
  return (
    <Panel loose style={st.bar}>
      <View style={st.row}>
        <Icon name="sparkle-fill" size={18} tone="key" />
        <Txt kind="note" tone="ink2" accessibilityLiveRegion="polite" style={st.said}>{said}</Txt>
        <RoundButton size={40} icon="arrows_clockwise-regular" label={t("suggestions.enrich.refresh")} disabled={busy} busy={preparing} onPress={onRefresh} />
      </View>
    </Panel>
  );
});

const st = StyleSheet.create({
  bar: { marginBottom: 14, paddingVertical: 12, paddingHorizontal: 16 },
  row: { flexDirection: "row", alignItems: "center", gap: 12 },
  said: { flex: 1 },
});
