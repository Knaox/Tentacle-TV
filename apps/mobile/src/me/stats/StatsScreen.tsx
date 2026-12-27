/**
 * VOS STATISTIQUES : le temps passé, quand, devant quoi, et ce que les recommandations en ont compris. La période règle toute la
 * page ; en changer garde l'ancienne sous les yeux le temps de la nouvelle. Les règles et les textes viennent du moteur.
 */
import { useEffect, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useLocalSearchParams } from "expo-router";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import { VIEWING_STATS_PERIODS, type ViewingStatsPeriod } from "@tentacle-tv/shared";
import { Bone, Button, GiantTitle, Message, Segmented, Txt, useContentWidth } from "@/kit";
import { useGoToRoot } from "@/kit/shell";
import { MePage } from "../parts/Page";
import { Figures } from "./Figures";
import { ShareSheet } from "./ShareSheet";
import { StatsBody } from "./StatsBody";
import { useStats, type StatsView } from "./useStats";
import { useStatsFormat } from "./useStatsFormat";

const parsePeriod = (raw: unknown): ViewingStatsPeriod => ((VIEWING_STATS_PERIODS as readonly unknown[]).includes(raw) ? raw as ViewingStatsPeriod : "all");

export function StatsScreen() {
  const f = useStatsFormat();
  const params = useLocalSearchParams<{ period?: string }>();
  const [period, setPeriod] = useState<ViewingStatsPeriod>(() => parsePeriod(params.period));
  const [sharing, setSharing] = useState(false);
  const query = useStats(period);
  // L'autre période reste à l'écran jusqu'à ce que la nouvelle soit là.
  const last = useRef<StatsView | undefined>(undefined);
  useEffect(() => { if (query.data) last.current = query.data; }, [query.data]);
  const view = query.data ?? last.current;
  const served = useCoreFeature("community.share");
  const { data: allowed } = useCoreQuery(served ? { domain: "community", type: "shareAccess" } as const : null);
  if (query.status === "refused" && !view) {
    const old = query.code === "server_not_found";
    return (
      <MePage title={f.t("title")}>
        <Message art="sad" title={f.t(old ? "outdatedTitle" : "errorTitle")} text={f.t(old ? "outdatedBody" : "errorBody")}>
          {old ? null : <Button kind="action" wide icon="arrow_clockwise-bold" onPress={() => void query.reload()}>{f.t("retry")}</Button>}
        </Message>
      </MePage>
    );
  }
  if (view && !view.stats.hasHistory) return <NeverWatched />;
  return (
    <MePage title={f.t("title")} bare wide>
      <Lead view={view} period={period} />
      <Segmented
        label={f.t("periodGroup")} value={period} onChange={setPeriod} style={st.period}
        options={VIEWING_STATS_PERIODS.map((key) => ({ key, label: f.t(`period_${key}`) }))}
      />
      {view ? (
        <View style={query.data ? null : st.passing}>
          <Figures view={view} />
          <StatsBody view={view} onShowAll={() => setPeriod("all")} />
          {allowed ? <Button kind="action" size="big" wide icon="share_network-regular" onPress={() => setSharing(true)} style={st.share}>{f.t("shareCta")}</Button> : null}
        </View>
      ) : <View style={st.waiting}>{[0, 1, 2].map((i) => <Bone key={i} height={120} radius={20} rank={i} />)}</View>}
      {allowed ? <ShareSheet visible={sharing} onClose={() => setSharing(false)} period={period} /> : null}
    </MePage>
  );
}

/** « Cette année, vous avez regardé 328 heures », et ce que cela représente. */
function Lead({ view, period }: { view: StatsView | undefined; period: ViewingStatsPeriod }) {
  const f = useStatsFormat();
  const width = useContentWidth();
  const hero = view?.page.hero;
  return (
    <View style={st.lead}>
      <Txt tone="ink2">{f.t(`heroLead_${period}`)}</Txt>
      {hero ? <GiantTitle size="page" max={76} lines={1} width={width}>{`${hero.value} ${f.t(hero.unit === "hours" ? "unitHours" : "unitMinutes", { count: hero.count })}`}</GiantTitle> : <Bone width="70%" height={62} radius={12} />}
    </View>
  );
}

function NeverWatched() {
  const f = useStatsFormat();
  const goToRoot = useGoToRoot();
  return (
    <MePage title={f.t("title")}>
      <Message art="mascot" title={f.t("emptyTitle")} text={f.t("emptyBody")}><Button kind="action" wide icon="film_strip-fill" onPress={() => goToRoot("/libraries")}>{f.t("emptyCta")}</Button></Message>
    </MePage>
  );
}

const st = StyleSheet.create({
  lead: { gap: 4 },
  period: { marginTop: 18, maxWidth: 460 },
  passing: { opacity: 0.55 },
  waiting: { marginTop: 24, gap: 16 },
  share: { marginTop: 34, maxWidth: 460 },
});
