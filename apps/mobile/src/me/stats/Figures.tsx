import { StyleSheet, View } from "react-native";
import { Title, Txt, useKitSize } from "@/kit";
import type { StatsView } from "./useStats";
import { useStatsFormat } from "./useStatsFormat";

/** Sous deux heures, le profil n'est pas encore net : la page le dit. */
const LITTLE_S = 7_200;

/** Les quatre comptes, ce qu'ils représentent, et d'où vient la mesure. */
export function Figures({ view: { stats, page } }: { view: StatsView }) {
  const f = useStatsFormat();
  const { wide } = useKitSize();
  const { totals, measuredSince } = stats;
  const days = Math.floor(totals.seconds / 86_400);
  const movies = Math.floor(totals.seconds / LITTLE_S);
  const like = days >= 1 ? f.t("heroDays", { count: days }) : movies >= 2 ? f.t("heroMovies", { count: movies }) : null;
  const since = measuredSince ? f.isoDay(measuredSince, true) : "";
  const source = totals.measuredSeconds <= 0 ? f.t("sourceEstimated") : f.t(totals.estimatedSeconds > 0 ? "sourceMixed" : "sourceMeasured", { date: since });
  const cells = [
    { key: "movies", value: page.movies, label: f.t("kpiMovies", { count: page.counts.movies }) },
    { key: "episodes", value: page.episodes, label: f.t("kpiEpisodes", { count: page.counts.episodes }) },
    { key: "series", value: page.series, label: f.t("kpiSeries", { count: page.counts.series }) },
    { key: "days", value: page.activeDays, label: f.t("kpiDays", { count: page.counts.activeDays }) },
  ];
  return (
    <View style={st.block}>
      {page.empty ? null : (
        <View style={st.grid}>
          {cells.map((cell) => (
            <View key={cell.key} accessible accessibilityLabel={`${cell.value} ${cell.label}`} style={{ width: wide ? "25%" : "50%" }}>
              <Title size="card">{cell.value}</Title>
              <Txt kind="note" tone="ink3">{cell.label}</Txt>
            </View>
          ))}
        </View>
      )}
      <Txt kind="note" tone="ink3">{[like, source].filter(Boolean).join(". ")}</Txt>
      {totals.seconds > 0 && totals.seconds < LITTLE_S ? <Txt kind="note" tone="ink3">{f.t("littleHistory")}</Txt> : null}
    </View>
  );
}

const st = StyleSheet.create({ block: { marginTop: 22, gap: 6 }, grid: { flexDirection: "row", flexWrap: "wrap", rowGap: 18, marginBottom: 10 } });
