/** Octave mobile — où en est « Enrichir » : ce qu'il propose, ce qu'il prépare, et de quoi en demander d'autres. Éteint : rien. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicEnrich } from "@tentacle-tv/api-client";
import { Icon, Panel, RoundButton, Txt } from "@/kit";

export const EnrichBar = memo(function EnrichBar({ enrich }: { enrich: MusicEnrich }) {
  const { t } = useTranslation("music");
  if (!enrich.enabled) return null;
  const count = enrich.state?.keepAfterPlays ?? null;
  const said = enrich.preparing ? t("suggestions.enrich.preparing")
    : enrich.failed ? t("suggestions.enrich.failed")
    : enrich.suggestions.length === 0 ? t("suggestions.enrich.empty")
    : count !== null ? t("suggestions.enrich.keptAfter", { count }) : t("suggestions.enrich.hint");
  return (
    <Panel loose style={st.bar}>
      <View style={st.row}>
        <Icon name="sparkle-fill" size={18} tone="key" />
        <Txt kind="note" tone="ink2" accessibilityLiveRegion="polite" style={st.said}>{said}</Txt>
        <RoundButton size={40} icon="arrows_clockwise-regular" label={t("suggestions.enrich.refresh")} disabled={enrich.busy} busy={enrich.preparing} onPress={() => void enrich.refresh()} />
      </View>
    </Panel>
  );
});

const st = StyleSheet.create({
  bar: { marginBottom: 14, paddingVertical: 12, paddingHorizontal: 16 },
  row: { flexDirection: "row", alignItems: "center", gap: 12 },
  said: { flex: 1 },
});
