/** Les statistiques d'une période, telles que le moteur les prépare. La carte de « Moi » et la page posent la même question : une seule demande. */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { StatsInsight } from "@tentacle-tv/core/generated/StatsInsight";
import type { StatsPage } from "@tentacle-tv/core/generated/StatsPage";
import type { ViewingStats, ViewingStatsPeriod } from "@tentacle-tv/shared";
import { deviceTimeZone } from "@tentacle-tv/shared";
import { useOfflineMode } from "@/offline/useOfflineMode";

export interface StatsView {
  /** La réponse du serveur : son contrat est celui du web. */
  stats: ViewingStats;
  insight: StatsInsight;
  page: StatsPage;
}

export function useStatsAsk(period: ViewingStatsPeriod, refresh = false) {
  const { i18n } = useTranslation();
  const lang = i18n.language.startsWith("fr") ? "fr" : "en";
  return useMemo(() => ({ domain: "community", type: "stats", period, lang, timeZone: deviceTimeZone(), refresh, tzOffsetMinutes: -new Date().getTimezoneOffset() } as const), [period, lang, refresh]);
}

/** Seul un serveur Tentacle les tient, et pas hors ligne. */
export function useStatsHere(): boolean {
  const served = useCoreFeature("community.stats");
  return !useOfflineMode() && served;
}

export function useStats(period: ViewingStatsPeriod, enabled = true) {
  const ask = useStatsAsk(period);
  const query = useCoreQuery(enabled ? ask : null);
  return { ...query, data: query.data as unknown as StatsView | undefined };
}
