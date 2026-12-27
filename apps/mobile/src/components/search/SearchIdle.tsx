/** La recherche avant la première lettre : ce qu'on a cherché, là où l'on en était, les genres à parcourir. */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { CardModel } from "@tentacle-tv/core/generated/CardModel";
import type { SearchGenre } from "@tentacle-tv/core/generated/SearchGenre";
import { DarkSkin, Divider, Grid, Icon, Press, Rail, ResumeCard, Section, SkinFade, Title, Txt, useKitSize, useSkin } from "@/kit";
import { aimPlayer, openPlayer } from "@/player/openPlayer";
import { useCounts } from "@/hooks/useCounts";

interface SearchIdleProps {
  onQuery: (query: string) => void;
  onGenre: (name: string) => void;
}

const GENRE_IMAGES = { posterHeight: 0, bannerHeight: 360, logoHeight: 0, quality: 78 };
const RESUME_IMAGES = { posterHeight: 300, bannerHeight: 330, logoHeight: 0, quality: 80 };
const RESUMED = 10;

export const SearchIdle = memo(function SearchIdle({ onQuery, onGenre }: SearchIdleProps) {
  const { t } = useTranslation(["search", "watchlist"]);
  const { pad } = useKitSize();
  const genres = useCoreQuery({ domain: "library", type: "searchGenres", imageSizes: GENRE_IMAGES });
  const resumed = useCoreQuery({ domain: "library", type: "homeRowCards", row: "resume", imageSizes: RESUME_IMAGES });
  const going = useMemo(() => (resumed.data ?? []).slice(0, RESUMED), [resumed.data]);
  return (
    <>
      <Recent onQuery={onQuery} />
      {going.length > 0 ? (
        <Section title={t("search:continueWatching")}>
          <Rail items={going} keyOf={(card) => card.key} itemWidth={pad ? 188 : 152} render={(card) => <Resumed card={card} />} />
        </Section>
      ) : null}
      {genres.data && genres.data.length > 0 ? (
        <Section title={t("search:browseGenres")}>
          <Grid items={genres.data} keyOf={(genre) => genre.name} columns={2} min={230} gap={12} rowGap={12} render={(genre) => <Genre genre={genre} onPress={() => onGenre(genre.name)} />} />
        </Section>
      ) : null}
    </>
  );
});

function Recent({ onQuery }: { onQuery: (query: string) => void }) {
  const { t } = useTranslation("search");
  const recent = useCoreQuery({ domain: "library", type: "recentSearchList" });
  const intent = { domain: "library", type: "recentSearchList" } as const;
  const forget = useCoreGesture({
    ask: (query: string) => ({ domain: "library", type: "recentSearchRemove", query }) as const,
    show: (query, cache) => cache.patch(intent, (list) => list.filter((one) => one !== query)),
  });
  const clear = useCoreGesture({
    ask: () => ({ domain: "library", type: "recentSearchClear" }) as const,
    show: (_, cache) => cache.patch(intent, () => []),
  });
  if (!recent.data || recent.data.length === 0) return null;
  return (
    <Section title={t("recent")} more={t("clearRecent")} onMore={() => void clear.run(undefined)} style={st.first}>
      {recent.data.map((query, i) => (
        <View key={query}>
          {i > 0 ? <Divider /> : null}
          <View style={st.recent}>
            <Press label={query} scale={0.985} onPress={() => onQuery(query)} style={st.query}>
              <Icon name="clock_counter_clockwise-regular" size={20} tone="ink3" />
              <Txt kind="row" lines={1} style={st.grow}>{query}</Txt>
            </Press>
            <Press label={`${t("removeRecent")} : ${query}`} onPress={() => void forget.run(query)} style={st.forget}><Icon name="x-bold" size={13} tone="ink3" /></Press>
          </View>
        </View>
      ))}
    </Section>
  );
}

function Resumed({ card }: { card: CardModel }) {
  const { t } = useTranslation("watchlist");
  const { item } = card;
  const title = item.Type === "Episode" && item.SeriesName ? item.SeriesName : item.Name;
  return (
    <ResumeCard
      title={title} note={item.Type === "Episode" ? item.Name : undefined} picture={card.bannerUrl ?? card.posterUrl} still={card.resumeFrame} progress={card.progressPercent / 100}
      spoken={t("resumeNamed", { title })} origin={`media:${item.Id}`} onPressIn={() => aimPlayer(item.Id)} onPress={() => openPlayer(item.Id)}
    />
  );
}

function Genre({ genre, onPress }: { genre: SearchGenre; onPress: () => void }) {
  return <DarkSkin><GenreFace genre={genre} onPress={onPress} /></DarkSkin>;
}

function GenreFace({ genre, onPress }: { genre: SearchGenre; onPress: () => void }) {
  const { counted } = useCounts();
  const { t } = useTranslation("search");
  const { pad } = useKitSize();
  const { styles } = useSkin();
  return (
    <Press label={`${genre.name}, ${t("titles", counted(genre.count))}`} onPress={onPress}>
      <Animated.View style={[st.genre, { height: pad ? 130 : 104 }, styles.fill.stage]}>
        {genre.image ? <Image source={genre.image} style={StyleSheet.absoluteFill} contentFit="cover" transition={180} accessible={false} /> : null}
        <SkinFade role="stage" at={[0, 0.5, 1]} alphas={[0.1, 0.42, 0.94]} style={StyleSheet.absoluteFill} />
        <View style={st.genreName}><Title size="item" lines={2}>{genre.name}</Title></View>
      </Animated.View>
    </Press>
  );
}

const st = StyleSheet.create({
  first: { marginTop: 6 },
  recent: { flexDirection: "row", alignItems: "center" },
  query: { flex: 1, flexDirection: "row", alignItems: "center", gap: 14, minHeight: 56 },
  grow: { flex: 1 },
  forget: { width: 44, height: 44, marginRight: -12, alignItems: "center", justifyContent: "center" },
  genre: { borderRadius: 18, overflow: "hidden", borderCurve: "continuous" },
  genreName: { position: "absolute", left: 14, right: 14, bottom: 12 },
});
