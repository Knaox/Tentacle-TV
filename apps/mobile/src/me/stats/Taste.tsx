/** CE QUE VOUS AIMEZ : les titres qui pèsent dans les recommandations et pourquoi, les avis donnés, et ce qui attend dans Ma liste. */
import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useCoreFeature } from "@tentacle-tv/api-client";
import type { ViewingStatsSignals, ViewingStatsTasteTitle } from "@tentacle-tv/shared";
import { Button, PosterCard, Rail, Tag, Txt, useKitSize } from "@/kit";
import { openTitleSheet } from "@/title/titleSheetStore";
import { Block } from "./parts";
import type { StatsView } from "./useStats";
import { useStatsFormat, type StatsFormat } from "./useStatsFormat";
import { useTitleOpener } from "./useTitleOpener";

const SIGNALS = ["ratings", "superlikes", "likes", "dislikes", "likedPeople", "favorites"] as const satisfies readonly (keyof ViewingStatsSignals)[];
/** Une part d'animés plus petite ne dit rien. */
const ANIME_FROM = 0.05;

const whyOf = (f: StatsFormat, title: ViewingStatsTasteTitle) => title.reasons.slice(0, 2).map((reason) => (
  reason === "rating" && title.rating !== null ? f.t("reason_rating", { rating: f.number(title.rating, title.rating % 1 ? 1 : 0) }) : f.t(`reason_${reason}`)
)).join(", ");

export const Taste = memo(function Taste({ view: { stats: { taste }, page } }: { view: StatsView }) {
  const f = useStatsFormat();
  const router = useRouter();
  const { pad } = useKitSize();
  const { open, hold } = useTitleOpener();
  const refines = useCoreFeature("discovery.refine");
  const render = useCallback((title: ViewingStatsTasteTitle, i: number) => {
    const poster = page.tastePosters[i] ?? null;
    const { jellyfinId } = title;
    // Un titre que la bibliothèque n'a pas : la feuille dit ce qu'on peut en faire.
    const ask = () => openTitleSheet({ key: title.key, title: title.title, poster });
    return <PosterCard title={title.title} note={whyOf(f, title)} picture={poster} origin={jellyfinId ? `media:${jellyfinId}` : undefined} onPress={jellyfinId ? () => open(jellyfinId) : ask} onLongPress={jellyfinId ? () => hold(jellyfinId, title.title, poster) : ask} />;
  }, [page.tastePosters, f, open, hold]);
  const refine = refines ? <Button size="small" icon="sliders_horizontal-regular" onPress={() => router.push({ pathname: "/for-you", params: { section: "refine" } })} style={st.refine}>{f.t("tasteRefine")}</Button> : null;
  const signals = SIGNALS.filter((key) => taste.signals[key] > 0);
  const waiting = taste.potential?.count ?? 0;
  return (
    <>
      {!taste.available || taste.loved.length === 0 ? (
        <Block title={f.t("tasteTitle")}><Txt tone="ink2">{f.t("tasteUnavailable")}</Txt>{refine}</Block>
      ) : (
        <Block title={f.t("tasteTitle")} note={f.t("tasteHint")}>
          <Rail items={taste.loved} keyOf={(title) => title.key} render={render} itemWidth={pad ? 150 : 122} />
          <View style={st.signals}>
            {signals.map((key) => <Tag key={key}>{`${f.number(taste.signals[key])} ${f.t(`signal_${key}`, { count: taste.signals[key] })}`}</Tag>)}
            {taste.signals.ratingAverage !== null ? <Tag>{f.t("signalAverage", { average: f.number(taste.signals.ratingAverage, 1) })}</Tag> : null}
            {taste.animeShare >= ANIME_FROM ? <Tag>{f.t("tasteAnime", { share: f.percent(taste.animeShare) })}</Tag> : null}
          </View>
          {refine}
        </Block>
      )}
      {waiting > 0 ? (
        <Block title={f.t("potentialTitle")} note={f.t("potentialBody", { count: waiting })}>
          <Button size="small" icon="bookmark_simple-regular" onPress={() => router.push("/watchlist")} style={st.list}>{f.t("potentialCta")}</Button>
        </Block>
      ) : null}
    </>
  );
});

const st = StyleSheet.create({ signals: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 16 }, refine: { alignSelf: "flex-start", marginTop: 16 }, list: { alignSelf: "flex-start" } });
