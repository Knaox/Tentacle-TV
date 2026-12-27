/** Le corps des statistiques, dans l'ordre du bureau : le temps en couleurs, quand, quoi, comment, qui, les records, et ce qu'on aime. Une section sans rien à dire n'existe pas. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { listeningState } from "@tentacle-tv/shared";
import { Button, EmptyLine, useKitSize } from "@/kit";
import { AfterOpen } from "@/kit/navigation";
import { AboutFigures } from "./AboutFigures";
import { Frieze } from "./Frieze";
import { Decades, Devices, Genres, Listening, Origins, Split } from "./Habits";
import { Block } from "./parts";
import { Persona } from "./Persona";
import { Records } from "./Records";
import { Rhythm } from "./Rhythm";
import { Taste } from "./Taste";
import { Movies, People, Series } from "./Titles";
import type { StatsView } from "./useStats";
import { useStatsFormat } from "./useStatsFormat";

export const StatsBody = memo(function StatsBody({ view, onShowAll }: { view: StatsView; onShowAll: () => void }) {
  const f = useStatsFormat();
  const { wide } = useKitSize();
  const { stats, insight, page } = view;
  if (page.empty) {
    return (
      <View style={st.empty}>
        <EmptyLine title={f.t("periodEmptyTitle")} text={f.t("periodEmptyBody")} />
        <Button onPress={onShowAll} style={st.all}>{f.t("periodEmptyCta")}</Button>
        <Taste view={view} />
        <AboutFigures stats={stats} />
      </View>
    );
  }
  const pairs = [
    stats.genres.length > 0 ? <Genres key="genres" view={view} /> : null,
    <Split key="split" stats={stats} />,
    stats.decades.length > 0 ? <Decades key="decades" stats={stats} /> : null,
    listeningState(stats.listening) !== "hidden" ? <Listening key="listening" stats={stats} /> : null,
    stats.origins.countries.length > 0 ? <Origins key="origins" stats={stats} /> : null,
    stats.devices.length > 0 ? <Devices key="devices" stats={stats} /> : null,
  ].filter(Boolean);
  return (
    <>
      {insight.frieze ? (
        <Block title={f.t(stats.period === "year" ? "friezeTitle_year" : "friezeTitle")} note={f.t(`friezeHint_${insight.frieze.unit}`)}><Frieze key={stats.period} frieze={insight.frieze} /></Block>
      ) : null}
      <Rhythm view={view} />
      <AfterOpen height={600}>
        <Persona view={view} />
        <View style={wide ? st.pairs : null}>{pairs.map((node, i) => <View key={i} style={wide ? st.half : null}>{node}</View>)}</View>
        <Movies stats={stats} />
        <Series stats={stats} />
        <People stats={stats} />
        <Records records={stats.records} />
        <Taste view={view} />
        <AboutFigures stats={stats} />
      </AfterOpen>
    </>
  );
});

const st = StyleSheet.create({
  empty: { marginTop: 24 },
  all: { alignSelf: "flex-start", marginTop: 12 },
  pairs: { flexDirection: "row", flexWrap: "wrap", columnGap: 44 },
  half: { flexBasis: "44%", flexGrow: 1 },
});
