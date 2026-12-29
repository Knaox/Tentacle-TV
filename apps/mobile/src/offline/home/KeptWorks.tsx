import { memo, useCallback, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { OfflineHomeCard } from "@tentacle-tv/core/generated/OfflineHomeCard";
import type { OfflineHomeView } from "@tentacle-tv/core/generated/OfflineHomeView";
import { Chips, EmptyLine, Grid, PosterCard, SearchField, Section } from "@/kit";
import { artUri } from "../engine/deviceFiles";
import type { Say } from "../parts/words";
import { openKeptSheet } from "./keptSheet";
import type { OfflineHomeState } from "./useOfflineHome";

/** En dessous, tout se voit d'un coup d'œil : ni recherche, ni filtre. */
const MANY = 9;
const ALL = "";

/** Tout ce que l'appareil garde, par ordre alphabétique : une affiche par film, une par série. */
export const KeptWorks = memo(function KeptWorks({ home, view }: { home: OfflineHomeState; view: OfflineHomeView }) {
  const { t } = useTranslation(["offline", "common"]);
  const router = useRouter();
  const { search, setSearch, library, setLibrary } = home;
  const count = view.libraries.reduce((sum, one) => sum + one.works, 0);
  const libraries = useMemo(() => [
    { key: ALL, label: t("offline:homeAll") },
    ...view.libraries.map((one) => ({ key: one.id, label: one.name ?? t(one.films ? "offline:homeFilms" : "offline:homeSeries") })),
  ], [view.libraries, t]);
  const render = useCallback((card: OfflineHomeCard, cell: number) => (
    <PosterCard
      title={card.name.title} note={card.episodes > 0 ? t("offline:rowEpisodes", { count: card.episodes }) : undefined} width={cell}
      picture={artUri(card.art.poster)} origin={`media:${card.detailId}`} seen={card.watched} progress={card.percent === null ? undefined : card.percent / 100}
      spoken={card.watched ? t("offline:watched") : undefined} onPress={() => router.push(`/media/${card.detailId}`)}
      onLongPress={() => openKeptSheet(card, t as Say)} holdLabel={t("offline:manage")}
    />
  ), [t, router]);
  const wanted = search !== "" || library !== null;
  return (
    <Section title={t("offline:homeWorks")}>
      {count >= MANY || wanted ? (
        <SearchField value={search} onChange={setSearch} placeholder={t("offline:searchPlaceholder")} clearLabel={t("common:clearSearch")} style={st.search} />
      ) : null}
      {view.libraries.length > 1 ? (
        <View style={st.filter}>
          <Chips label={t("offline:homeWorks")} options={libraries} value={library ?? ALL} onChange={(key) => setLibrary(key === ALL ? null : key)} />
        </View>
      ) : null}
      {view.works.length > 0 ? <Grid rowGap={20} items={view.works} keyOf={(card) => card.key} render={render} /> : <EmptyLine title={t("offline:noResults")} />}
    </Section>
  );
});

const st = StyleSheet.create({ search: { marginBottom: 14 }, filter: { marginBottom: 18 } });
