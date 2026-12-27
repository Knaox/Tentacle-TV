import { StyleSheet, View } from "react-native";
import type { ViewingStatsRecords } from "@tentacle-tv/shared";
import { Panel, Title, Txt, useKitSize } from "@/kit";
import { Block } from "./parts";
import { useStatsFormat } from "./useStatsFormat";

/** Sous une minute, une lecture d'essai n'est pas un record ; une suite commence à deux jours. */
const LEAST_S = 60;

export function Records({ records: { biggestDay, longestStreak, binge, longestSession } }: { records: ViewingStatsRecords }) {
  const f = useStatsFormat();
  const { pad } = useKitSize();
  const cards = [
    biggestDay && biggestDay.seconds >= LEAST_S ? { key: "biggestDay", value: f.duration(biggestDay.seconds), detail: f.day(biggestDay.date, true) } : null,
    longestStreak && longestStreak.days >= 2 ? { key: "longestStreak", value: f.t("recordDetail_longestStreak", { count: longestStreak.days }), detail: f.t("streakSpan", { from: f.day(longestStreak.from), to: f.day(longestStreak.to, true) }) } : null,
    binge && binge.seconds > 0 ? { key: "binge", value: f.duration(binge.seconds), detail: f.t("bingeDetail", { series: binge.seriesName, count: binge.episodes, date: f.day(binge.date, true) }) } : null,
    longestSession && longestSession.seconds >= LEAST_S ? { key: "longestSession", value: f.duration(longestSession.seconds), detail: f.t("recordSessionDetail", { title: longestSession.title, date: f.day(longestSession.date, true) }) } : null,
  ].filter((card) => card !== null);
  if (cards.length === 0) return null;
  return (
    <Block title={f.t("recordsTitle")}>
      <View style={st.grid}>
        {cards.map((card) => (
          <Panel key={card.key} loose style={pad ? st.half : st.whole}>
            <Txt kind="note" tone="ink3">{f.t(`record_${card.key}`)}</Txt>
            <Title size="section">{card.value}</Title>
            <Txt kind="note" tone="ink2" style={st.detail}>{card.detail}</Txt>
          </Panel>
        ))}
      </View>
    </Block>
  );
}

const st = StyleSheet.create({ grid: { flexDirection: "row", flexWrap: "wrap", gap: 12 }, whole: { width: "100%" }, half: { flexBasis: "44%", flexGrow: 1 }, detail: { marginTop: 4 } });
