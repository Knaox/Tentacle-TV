/** Mon année, d'un coup d'œil : combien d'heures, et quand. Toucher ouvre les statistiques. Absente sans serveur Tentacle : aucune place vide. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Bone, Press, Title, Txt, useSkin } from "@/kit";
import { useStats, useStatsHere } from "../stats/useStats";

/** Un trait par mois ou par jour : au-delà, ils ne se distingueraient plus. */
const BARS = 46;

export function YearCard() {
  const { t } = useTranslation(["settingsMobile", "stats"]);
  const { styles } = useSkin();
  const router = useRouter();
  const shown = useStatsHere();
  const { data, status } = useStats("year", shown);
  if (!shown || status === "refused" && !data) return null;
  const unit = data ? t(data.page.hero.unit === "hours" ? "stats:unitHours" : "stats:unitMinutes", { count: data.page.hero.count }) : "";
  const headline = data ? (data.page.empty ? t("me.yearEmpty") : t("me.year", { value: `${data.page.hero.value} ${unit}` })) : " ";
  const times = data?.stats.timeline.buckets.slice(-BARS).map((bucket) => bucket.measuredSeconds + bucket.estimatedSeconds) ?? [];
  return (
    <Press label={`${t("stats:title")}, ${headline}`} scale={0.985} onPress={() => router.push("/stats?period=year")} style={st.card}>
      <Animated.View style={[StyleSheet.absoluteFill, st.ground, styles.fill.bg1]} />
      {data && !data.page.empty ? <Bars times={times} /> : null}
      {data ? <Title size="section">{headline}</Title> : <Bone width="62%" height={26} radius={8} />}
      <Txt kind="note" tone="ink3" style={st.note}>{t("stats:title")}</Txt>
    </Press>
  );
}

const Bars = memo(function Bars({ times }: { times: readonly number[] }) {
  const { styles } = useSkin();
  const top = Math.max(1, ...times);
  return (
    <View style={st.bars} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      {times.map((time, i) => <Animated.View key={i} style={[st.bar, { height: `${Math.max(4, (time / top) * 100)}%` }, time > 0 ? styles.fill.key : styles.fill.fill2]} />)}
    </View>
  );
});

const st = StyleSheet.create({
  card: { marginTop: 10, padding: 18 },
  ground: { borderRadius: 22 },
  bars: { height: 62, flexDirection: "row", alignItems: "flex-end", gap: 3, marginBottom: 14 },
  bar: { flex: 1, maxWidth: 34, borderRadius: 3 },
  note: { marginTop: 4 },
});
