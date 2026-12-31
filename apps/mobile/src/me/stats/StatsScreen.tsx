/**
 * VOS STATISTIQUES : le temps passé, quand, devant quoi, et ce que les recommandations en ont compris. La période règle toute la
 * page ; en changer garde l'ancienne sous les yeux le temps de la nouvelle. Les règles et les textes viennent du moteur.
 */
import { useEffect, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useLocalSearchParams } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { StatsSheet } from "@tentacle-tv/core/generated/StatsSheet";
import { Bone, Button, GiantTitle, Message, Txt, useContentWidth } from "@/kit";
import { useGoToRoot } from "@/kit/shell";
import { useSay } from "@/utils/said";
import { MePage } from "../parts/Page";
import { Figures } from "./Figures";
import { PeriodPicker } from "./PeriodPicker";
import { periodOf, type Period } from "./periods";
import { ShareSheet } from "./ShareSheet";
import { StatsBody } from "./StatsBody";
import { useStats } from "./useStats";

export function StatsScreen() {
  const { t } = useTranslation("stats");
  const params = useLocalSearchParams<{ period?: string }>();
  const [period, setPeriod] = useState<Period>(() => periodOf(params.period));
  const [sharing, setSharing] = useState(false);
  const query = useStats(period);
  // L'autre période reste à l'écran jusqu'à ce que la nouvelle soit là.
  const last = useRef<StatsSheet | undefined>(undefined);
  useEffect(() => { if (query.data) last.current = query.data; }, [query.data]);
  const view = query.data ?? last.current;
  const served = useCoreFeature("community.share");
  const { data: allowed } = useCoreQuery(served ? { domain: "community", type: "shareAccess" } as const : null);
  if (query.status === "refused" && !view) {
    const old = query.code === "server_not_found";
    return (
      <MePage title={t("title")}>
        <Message art="sad" title={t(old ? "outdatedTitle" : "errorTitle")} text={t(old ? "outdatedBody" : "errorBody")}>
          {old ? null : <Button kind="action" wide icon="arrow_clockwise-bold" onPress={() => void query.reload()}>{t("retry")}</Button>}
        </Message>
      </MePage>
    );
  }
  if (view && !view.hasHistory) return <NeverWatched />;
  return (
    <MePage title={t("title")} bare wide>
      <Lead sheet={view} period={period} />
      <View style={st.period}><PeriodPicker label={t("periodGroup")} value={period} onChange={setPeriod} /></View>
      {view ? (
        <View style={query.data ? null : st.passing}>
          <Figures sheet={view} />
          <StatsBody sheet={view} onShowAll={() => setPeriod("all")} />
          {allowed ? <Button kind="action" size="big" wide icon="share_network-regular" onPress={() => setSharing(true)} style={st.share}>{t("shareCta")}</Button> : null}
        </View>
      ) : <View style={st.waiting}>{[0, 1, 2].map((i) => <Bone key={i} height={120} radius={20} rank={i} />)}</View>}
      {allowed ? <ShareSheet visible={sharing} onClose={() => setSharing(false)} period={period} /> : null}
    </MePage>
  );
}

/** « Cette année, vous avez regardé 328 heures », et ce que cela représente. */
function Lead({ sheet, period }: { sheet: StatsSheet | undefined; period: Period }) {
  const { t } = useTranslation("stats");
  const { say } = useSay();
  const width = useContentWidth();
  return (
    <View style={st.lead}>
      <Txt tone="ink2">{t(`heroLead_${period}`)}</Txt>
      {sheet ? <GiantTitle size="page" max={76} lines={1} width={width}>{`${sheet.hero} ${say(sheet.heroUnit)}`}</GiantTitle> : <Bone width="70%" height={62} radius={12} />}
    </View>
  );
}

function NeverWatched() {
  const { t } = useTranslation("stats");
  const goToRoot = useGoToRoot();
  return (
    <MePage title={t("title")}>
      <Message art="mascot" title={t("emptyTitle")} text={t("emptyBody")}><Button kind="action" wide icon="film_strip-fill" onPress={() => goToRoot("/libraries")}>{t("emptyCta")}</Button></Message>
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
