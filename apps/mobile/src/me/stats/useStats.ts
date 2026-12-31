/** Les statistiques d'une période, composées par le moteur. La carte de « Moi » et la page posent la même question : une seule demande. */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { deviceTimeZone, type Period } from "./periods";

/** Seul un serveur Tentacle les tient, et pas hors ligne. */
export function useStatsHere(): boolean {
  const served = useCoreFeature("community.stats");
  return !useOfflineMode() && served;
}

export function useStats(period: Period, enabled = true) {
  const { i18n } = useTranslation();
  const lang = i18n.language.startsWith("fr") ? "fr" : "en";
  const ask = useMemo(
    () => ({ domain: "community", type: "statsSheet", period, lang, timeZone: deviceTimeZone(), tzOffsetMinutes: -new Date().getTimezoneOffset() } as const),
    [period, lang],
  );
  return useCoreQuery(enabled ? ask : null);
}
