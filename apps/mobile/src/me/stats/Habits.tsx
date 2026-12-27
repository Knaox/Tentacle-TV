/** Ce qu'on regarde, en parts du temps : genres, formats, décennies, langues, pays, écrans. */
import { LISTENING_VERSIONS, listeningHeadline, listeningState, type ViewingStats } from "@tentacle-tv/shared";
import { StyleSheet, View } from "react-native";
import { Title, Txt } from "@/kit";
import { Bars, Block, type Bar } from "./parts";
import type { StatsView } from "./useStats";
import { useStatsFormat, type StatsFormat } from "./useStatsFormat";

/** Sous 1 %, « autres » ou « inconnue » ne valent pas une ligne. */
const LEAST = 0.01;
const rest = (f: StatsFormat, key: string, label: string, share: number, base: number): Bar[] => (
  share < LEAST ? [] : [{ key, label, share, value: f.percent(share), aside: f.duration(share * base) }]
);

export function Genres({ view: { page } }: { view: StatsView }) {
  const f = useStatsFormat();
  return <Block title={f.t("genresTitle")} note={f.t("genresNote")}><Bars items={page.genres.map((one) => ({ key: one.key, label: one.label, share: one.share, value: one.percent, aside: one.time }))} /></Block>;
}

export function Split({ stats }: { stats: ViewingStats }) {
  const f = useStatsFormat();
  const { movieSeconds, seriesSeconds, animeSeconds } = stats.split;
  const total = movieSeconds + seriesSeconds + animeSeconds;
  const parts = ([["movies", movieSeconds], ["series", seriesSeconds], ["anime", animeSeconds]] as const).filter(([, seconds]) => seconds > 0);
  if (parts.length === 0) return null;
  return <Block title={f.t("splitTitle")}><Bars items={parts.map(([key, seconds]) => ({ key, label: f.t(`split_${key}`), share: seconds / total, value: f.percent(seconds / total), aside: f.duration(seconds) }))} /></Block>;
}

export function Decades({ stats }: { stats: ViewingStats }) {
  const f = useStatsFormat();
  const top = Math.max(1, ...stats.decades.map((one) => one.seconds));
  return <Block title={f.t("decadesTitle")}><Bars items={stats.decades.map((one) => ({ key: String(one.decade), label: f.t("decadeLabel", { decade: one.decade }), share: one.seconds / top, value: f.duration(one.seconds) }))} /></Block>;
}

export function Origins({ stats }: { stats: ViewingStats }) {
  const f = useStatsFormat();
  const { countries, otherShare, unknownShare } = stats.origins;
  const total = stats.totals.seconds;
  const items = countries.map((one) => ({ key: one.key, label: one.label, share: one.share, value: f.percent(one.share), aside: f.duration(one.seconds) }));
  return <Block title={f.t("originsTitle")} note={f.t("originsHint")}><Bars items={[...items, ...rest(f, "other", f.t("originsOther"), otherShare, total), ...rest(f, "unknown", f.t("originsUnknown"), unknownShare, total)]} /></Block>;
}

export function Devices({ stats }: { stats: ViewingStats }) {
  const f = useStatsFormat();
  const total = stats.devices.reduce((sum, one) => sum + one.seconds, 0);
  if (total <= 0) return null;
  return (
    <Block title={f.t("devicesTitle")} note={f.t("devicesHint")}>
      <Bars items={stats.devices.map((one) => ({ key: `${one.device}|${one.client ?? ""}`, label: one.device === "other" && one.client ? one.client : f.t(`device_${one.device}`), share: one.seconds / total, value: f.percent(one.seconds / total), aside: f.duration(one.seconds) }))} />
    </Block>
  );
}

/** VF ou VO ? D'après la piste LUE. Trop peu de séances : la page dit depuis quand elle mesure, jamais un pourcentage tiré de trois films. */
export function Listening({ stats }: { stats: ViewingStats }) {
  const f = useStatsFormat();
  const one = stats.listening;
  const since = one.since ? f.isoDay(one.since, true) : "";
  if (listeningState(one) === "pending") return <Block title={f.t("listeningTitle")}><Txt tone="ink2">{f.t("listeningPending", { date: since })}</Txt></Block>;
  const lead = listeningHeadline(one);
  const { versions } = one;
  const heard: Bar[] = [
    ...one.languages.map((lang) => ({ key: lang.key, label: lang.label, share: lang.share, value: f.percent(lang.share), aside: f.duration(lang.seconds) })),
    ...rest(f, "other", f.t("listeningOther"), one.otherShare, one.knownSeconds),
  ];
  return (
    <Block title={f.t("listeningTitle")} note={lead ? f.t(`listeningHeadline_${lead.version}`) : f.t("listeningHint")}>
      {lead && versions ? (
        <View style={st.versions}>
          {LISTENING_VERSIONS.filter((key) => versions[key] > 0).map((key) => (
            <View key={key} style={st.version} accessible accessibilityLabel={`${f.t(`version_${key}`)}, ${f.percent(versions[key])}`}>
              <Title size="card">{f.percent(versions[key])}</Title><Txt kind="note" tone="ink3">{f.t(`version_${key}`)}</Txt>
            </View>
          ))}
        </View>
      ) : null}
      <Bars items={heard} />
      <Txt kind="note" tone="ink3" style={st.base}>{f.t("listeningBase", { date: since, duration: f.duration(one.knownSeconds) })}</Txt>
    </Block>
  );
}

const st = StyleSheet.create({ versions: { flexDirection: "row", flexWrap: "wrap", gap: 28, marginBottom: 18 }, version: { gap: 0 }, base: { marginTop: 12 } });
