import type { ViewingStats } from "@tentacle-tv/shared";
import { StyleSheet, View } from "react-native";
import { Txt } from "@/kit";
import { Block } from "./parts";
import { useStatsFormat } from "./useStatsFormat";

/** D'où viennent ces chiffres : ce qui est mesuré, ce qui est estimé, et ce qui n'est pas su. */
export function AboutFigures({ stats }: { stats: ViewingStats }) {
  const f = useStatsFormat();
  const lines = [
    stats.measuredSince ? f.t("aboutMeasured", { date: f.isoDay(stats.measuredSince, true) }) : null,
    f.t(stats.measuredSince ? "aboutEstimated" : "aboutNoMeasure"), f.t("aboutCounts"), f.t("aboutTimeZone", { timeZone: stats.timeZone }),
    stats.taste.computedAt ? f.t("aboutTaste", { date: f.isoDay(stats.taste.computedAt, true) }) : null,
    stats.origins.countries.length > 0 ? f.t("aboutOrigins") : null,
    stats.listening.since ? f.t("aboutListening", { date: f.isoDay(stats.listening.since, true) }) : null, f.t("aboutRecords"),
  ].filter((line) => line !== null);
  return <Block title={f.t("aboutTitle")}><View style={st.lines}>{lines.map((line) => <Txt key={line} kind="note" tone="ink3">{line}</Txt>)}</View></Block>;
}

const st = StyleSheet.create({ lines: { gap: 8, maxWidth: 620 } });
