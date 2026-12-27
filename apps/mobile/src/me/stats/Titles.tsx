/** Les titres et les visages qu'on a le plus regardés. */
import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useJellyfinClient } from "@tentacle-tv/api-client";
import { moviesRankMode, titleReasons, type ViewingStats, type ViewingStatsPerson, type ViewingStatsTitle } from "@tentacle-tv/shared";
import { PersonCard, PosterCard, Rail, Txt, useKitSize } from "@/kit";
import { useTitleOpener } from "./useTitleOpener";
import { Block } from "./parts";
import { useStatsFormat, type StatsFormat } from "./useStatsFormat";

/** « Noté 8/10, vu 2 fois, 3 h 40 » : l'avis d'abord, c'est lui qui classe. */
function noteOf(f: StatsFormat, title: ViewingStatsTitle, recent: boolean): string {
  if (recent && title.lastPlayedAt) return f.t("movieSeenOn", { date: f.isoDay(title.lastPlayedAt) });
  const said = titleReasons(title).map((one) => (one.kind === "viewings" ? f.t("viewings", { count: one.value })
    : one.kind === "rating" ? f.t("reason_rating", { rating: f.number(one.value, one.value % 1 ? 1 : 0) }) : f.t(`reason_${one.kind}`)));
  return [said[0], title.episodes > 0 ? f.t("seriesEpisodes", { count: title.episodes }) : null, title.seconds >= 60 ? f.duration(title.seconds) : null].filter(Boolean).slice(0, 2).join(", ");
}

const TitleRow = memo(function TitleRow({ titles, recent = false }: { titles: readonly ViewingStatsTitle[]; recent?: boolean }) {
  const f = useStatsFormat();
  const client = useJellyfinClient();
  const { pad } = useKitSize();
  const { open, hold } = useTitleOpener();
  const render = useCallback((title: ViewingStatsTitle) => {
    const poster = client.getImageUrl(title.id, "Primary", { width: 300, quality: 80, ...(title.primaryTag ? { tag: title.primaryTag } : {}) });
    return <PosterCard title={title.name} note={noteOf(f, title, recent)} picture={poster} origin={`media:${title.id}`} onPress={() => open(title.id)} onLongPress={() => hold(title.id, title.name, poster)} />;
  }, [client, f, recent, open, hold]);
  return <Rail items={titles} keyOf={(title) => title.id} render={render} itemWidth={pad ? 150 : 122} />;
});

export function Movies({ stats }: { stats: ViewingStats }) {
  const f = useStatsFormat();
  if (stats.movies.length === 0) return null;
  const mode = moviesRankMode(stats);
  return <Block title={f.t(mode === "preference" ? "moviesFavoritesTitle" : "moviesTitle")} note={f.t(`moviesHint_${mode}`)}><TitleRow titles={stats.movies} recent={mode === "recent"} /></Block>;
}

export function Series({ stats }: { stats: ViewingStats }) {
  const f = useStatsFormat();
  return stats.topSeries.length === 0 ? null : <Block title={f.t("seriesTitle")} note={f.t("seriesHint")}><TitleRow titles={stats.topSeries} /></Block>;
}

const PORTRAIT = "https://image.tmdb.org/t/p/w185";

export function People({ stats }: { stats: ViewingStats }) {
  const f = useStatsFormat();
  const { actors, directors } = stats.people;
  if (actors.length + directors.length === 0) return null;
  return (
    <Block title={f.t("peopleTitle")} note={f.t("peopleHint")}>
      <View style={st.people}>
        {actors.length > 0 ? <PeopleRow title={f.t("actorsTitle")} people={actors} /> : null}
        {directors.length > 0 ? <PeopleRow title={f.t("directorsTitle")} people={directors} /> : null}
      </View>
    </Block>
  );
}

function PeopleRow({ title, people }: { title: string; people: readonly ViewingStatsPerson[] }) {
  const f = useStatsFormat();
  const router = useRouter();
  const { pad } = useKitSize();
  const render = useCallback((person: ViewingStatsPerson) => (
    <PersonCard name={person.name} note={f.t("personTitles", { count: person.titles })} picture={person.profilePath ? `${PORTRAIT}${person.profilePath}` : null} onPress={() => router.push({ pathname: "/search", params: { q: person.name } })} />
  ), [f, router]);
  return (
    <View style={st.row}>
      <Txt kind="caption" tone="ink3">{title}</Txt>
      <Rail items={people} keyOf={(person) => `${person.role}-${person.tmdbId}`} render={render} itemWidth={pad ? 112 : 92} />
    </View>
  );
}

const st = StyleSheet.create({ people: { gap: 20 }, row: { gap: 8 } });
