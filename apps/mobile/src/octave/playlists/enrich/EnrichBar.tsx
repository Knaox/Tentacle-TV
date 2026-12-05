/**
 * Octave mobile — le bandeau d'une playlist ENRICHIE (M-18), sous sa tête : ce qui se passe (« Recherche de
 * suggestions… », rien à proposer, panne), la règle hors ligne (« Gardé sur cet appareil après N écoutes
 * complètes » — jamais « téléchargement ») et « Autres suggestions » (un nouveau tirage, à la demande seulement).
 */

import { memo } from "react";
import { Pressable, StyleSheet, Text, View } from "react-native";
import { RefreshCw, Sparkles } from "lucide-react-native";
import { useTranslation } from "react-i18next";
import type { MusicEnrich } from "@tentacle-tv/api-client";
import { typography } from "@/theme";
import { useOctaveColors } from "../../theme/octaveColors";

export const EnrichBar = memo(function EnrichBar({ enrich, gutter }: { enrich: MusicEnrich; gutter: number }) {
  const { t } = useTranslation("music");
  const colors = useOctaveColors();
  if (!enrich.enabled) return null;
  const keepAfter = enrich.state?.keepAfterPlays ?? null;
  const status = enrich.preparing
    ? t("suggestions.enrich.preparing")
    : enrich.failed
      ? t("suggestions.enrich.failed")
      : enrich.suggestions.length === 0
        ? t("suggestions.enrich.empty")
        : keepAfter !== null
          ? t("suggestions.enrich.keptAfter", { count: keepAfter })
          : t("suggestions.enrich.hint");
  return (
    <View style={[styles.bar, { marginHorizontal: gutter, backgroundColor: colors.pressed, borderColor: colors.line }]}>
      <Sparkles size={16} color={colors.accentText} />
      <Text style={[typography.small, styles.text, { color: colors.textSecondary }]} accessibilityLiveRegion="polite">
        {status}
      </Text>
      <Pressable
        onPress={() => void enrich.refresh()}
        disabled={enrich.busy || enrich.preparing}
        hitSlop={6}
        accessibilityRole="button"
        accessibilityLabel={t("suggestions.enrich.refresh")}
        style={({ pressed }) => [styles.refresh, { opacity: enrich.busy || enrich.preparing ? 0.4 : pressed ? 0.6 : 1 }]}
      >
        <RefreshCw size={15} color={colors.accentText} />
        <Text style={[typography.small, { color: colors.accentText, fontWeight: "600" }]}>{t("suggestions.enrich.refresh")}</Text>
      </Pressable>
    </View>
  );
});

const styles = StyleSheet.create({
  bar: { flexDirection: "row", alignItems: "center", gap: 8, paddingLeft: 12, borderRadius: 12, borderWidth: StyleSheet.hairlineWidth, marginBottom: 8, minHeight: 44 },
  text: { flex: 1 },
  refresh: { flexDirection: "row", alignItems: "center", gap: 6, minHeight: 44, paddingHorizontal: 12 },
});
