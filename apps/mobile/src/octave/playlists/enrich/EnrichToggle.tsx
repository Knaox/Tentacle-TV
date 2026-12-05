/**
 * Octave mobile — « Enrichir » (M-18) : le rond de la tête d'une playlist, à côté de « garder sur l'appareil ».
 * Allumé : l'étincelle pleine, au ton de l'accent ; pendant un tirage, une roue. Posé seulement si le serveur l'offre
 * (`useMusicEnrich().offered`) et en ligne.
 */

import { memo } from "react";
import { ActivityIndicator, StyleSheet } from "react-native";
import { Sparkles } from "lucide-react-native";
import { useTranslation } from "react-i18next";
import type { MusicEnrich } from "@tentacle-tv/api-client";
import { haptic } from "@/utils/haptics";
import { PressableScale } from "../../layout/PressableScale";
import { useOctaveColors } from "../../theme/octaveColors";

const SIZE = 44;

export const EnrichToggle = memo(function EnrichToggle({ enrich }: { enrich: MusicEnrich }) {
  const { t } = useTranslation("music");
  const colors = useOctaveColors();
  const on = enrich.enabled;
  const waiting = enrich.busy || enrich.preparing;
  return (
    <PressableScale
      pressedScale={0.94}
      accessibilityRole="switch"
      accessibilityLabel={t("suggestions.enrich.label")}
      accessibilityHint={t("suggestions.enrich.hint")}
      accessibilityState={{ checked: on, busy: waiting }}
      hitSlop={6}
      disabled={enrich.busy}
      onPress={() => {
        haptic("select");
        void enrich.setEnabled(!on);
      }}
      style={[styles.round, on ? { backgroundColor: colors.accent, borderColor: colors.accent } : { backgroundColor: colors.pressed, borderColor: colors.line }]}
    >
      {waiting ? <ActivityIndicator size="small" color={on ? "#fff" : colors.text} /> : <Sparkles size={21} color={on ? "#fff" : colors.text} fill={on ? "#fff" : "transparent"} />}
    </PressableScale>
  );
});

const styles = StyleSheet.create({
  round: { width: SIZE, height: SIZE, borderRadius: SIZE / 2, alignItems: "center", justifyContent: "center", borderWidth: StyleSheet.hairlineWidth },
});
