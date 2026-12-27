import { memo, type ReactNode } from "react";
import { StyleSheet } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { DiscoveryRecoBanner } from "@tentacle-tv/core/generated/DiscoveryRecoBanner";
import { Button, Panel, Txt } from "@/kit";

const HINTS = { generating: "generatingHint", exploring: "exploringHint", warming: "warmingHint", preliminary: "preliminaryHint" } as const;

/** Où en sont les recommandations : un constat à la fois, celui que choisit le moteur. Jamais une alerte ni un reproche. */
export const RecoBanner = memo(function RecoBanner({ banner, onCold }: { banner: DiscoveryRecoBanner; onCold: () => void }) {
  const { t } = useTranslation();
  const router = useRouter();
  switch (banner) {
    case "tmdbOff": return <Said text={`${t("reco:tmdbOffText")} ${t("reco:tmdbOffDeviceHint")}`} />;
    case "disabled":
      return <Said text={t("reco:disabledBanner")}><Button size="small" onPress={() => router.push("/settings/personalization")}>{t("reco:disabledBannerCta")}</Button></Said>;
    case "cold": return <Said text={t("reco:coldBannerHint")}><Button size="small" onPress={onCold}>{t("reco:coldBannerCta")}</Button></Said>;
    default: return <Txt kind="note" tone="ink3" style={st.hint}>{t(`reco:${HINTS[banner]}`)}</Txt>;
  }
});

function Said({ text, children }: { text: string; children?: ReactNode }) {
  return <Panel loose style={st.said}><Txt tone="ink2">{text}</Txt>{children}</Panel>;
}

const st = StyleSheet.create({
  said: { marginTop: 28, padding: 18, gap: 14, alignItems: "flex-start" },
  hint: { marginTop: 24 },
});
