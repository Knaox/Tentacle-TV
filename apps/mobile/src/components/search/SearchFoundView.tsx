/** Ce qu'une saisie a trouvé : le meilleur résultat, une section par type, les genres et studios, et ce qui est ailleurs. */
import { memo, useCallback, useMemo } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { SearchPersonFound } from "@tentacle-tv/core/generated/SearchPersonFound";
import type { SearchScreen } from "@tentacle-tv/core/generated/SearchScreen";
import type { SearchSection } from "@tentacle-tv/core/generated/SearchSection";
import type { SearchTab } from "@tentacle-tv/core/generated/SearchTab";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { originOf, holdTile, useAimTile, useOpenTile, useRating, useSpoken } from "@/components/catalog/tile";
import { useWords } from "@/components/collection/useWords";
import { Chip, Grid, Icon, Message, Button, PersonCard, PosterCard, Rail, Section, Txt, WideCard, useGutters, useKitSize } from "@/kit";
import { BestResult } from "./BestResult";
import { useGaps } from "./useGaps";

interface SearchFoundViewProps {
  found: SearchScreen;
  tab: SearchTab;
  /** Rien dans la bibliothèque, mais quelque chose ailleurs, ou qui arrive. */
  elsewhere: boolean;
  onTab: (tab: SearchTab) => void;
  onQuery: (query: string) => void;
  onFacet: (path: string) => void;
  /** Un résultat s'ouvre : la saisie qui y mène se retient. */
  onUse: () => void;
}

const TITLES: Record<SearchTab, string> = { all: "all", movies: "movies", series: "series", people: "people", collections: "collections", episodes: "episodes" };

export const SearchFoundView = memo(function SearchFoundView({ found, tab, elsewhere, onTab, onQuery, onFacet, onUse }: SearchFoundViewProps) {
  const { t } = useTranslation("search");
  const { left, right } = useGutters();
  const router = useRouter();
  const words = useWords();
  const openTile = useOpenTile();
  const open = useCallback((tile: TitleTile) => { onUse(); openTile(tile); }, [onUse, openTile]);
  const person = useCallback((id: string) => { onUse(); router.push(`/person/${id}`); }, [onUse, router]);
  const series = useMemo(() => [...(found.top?.tile ? [found.top.tile] : []), ...found.sections.flatMap((one) => (one.tab === "series" ? one.tiles : []))], [found]);
  const gaps = useGaps(series);
  if (found.empty) {
    return (
      <Message
        art={{ icon: "magnifying_glass_minus-regular" }} style={st.state}
        title={t(elsewhere ? "noLibraryResults" : "noResults", { query: found.query })} text={elsewhere ? undefined : t("noResultsHint")}
      >
        {found.correction ? <Button onPress={() => onQuery(found.correction!)}>{`${t("resultsFor")} « ${found.correction} »`}</Button> : null}
      </Message>
    );
  }
  return (
    <>
      {!found.ready ? <Notice icon="hourglass-regular" text={t("indexing")} /> : null}
      {found.correction ? <Notice icon="magnifying_glass-regular" text={`${t("resultsFor")} « ${found.correction} »`} /> : null}
      {found.partial ? <Notice icon="info-regular" text={t("partial")} /> : null}
      {found.top ? <BestResult top={found.top} gap={gaps.of(found.top.tile)} onOpen={open} onHold={holdTile} onPerson={person} onPlay={onUse} /> : null}
      {found.facets.length > 0 ? (
        <ScrollView horizontal showsHorizontalScrollIndicator={false} keyboardShouldPersistTaps="handled" style={[st.lane, { marginLeft: -left, marginRight: -right }]} contentContainerStyle={[st.facets, { paddingLeft: left, paddingRight: right }]}>
          {found.facets.map((facet) => (
            <Chip key={facet.path ?? facet.title} onPress={() => { if (facet.path) { onUse(); onFacet(facet.path); } }}>{`${facet.title}, ${words(facet.meta[0]).toLocaleLowerCase()}`}</Chip>
          ))}
        </ScrollView>
      ) : null}
      {found.sections.map((section) => (
        <Found
          key={section.tab} section={section} title={t(TITLES[section.tab] as "all")} whole={tab !== "all"} gapOf={gaps.of}
          onMore={section.more ? () => onTab(section.tab) : undefined} onOpen={open} onHold={holdTile} onPerson={person}
        />
      ))}
      {gaps.sheet}
    </>
  );
});

interface FoundProps {
  section: SearchSection;
  title: string;
  /** Un onglet : tout, en grille. */
  whole: boolean;
  gapOf: ReturnType<typeof useGaps>["of"];
  onMore?: () => void;
  onOpen: (tile: TitleTile) => void;
  onHold?: (tile: TitleTile) => void;
  onPerson: (id: string) => void;
}

function Found({ section, title, whole, gapOf, onMore, onOpen, onHold, onPerson }: FoundProps) {
  const { t } = useTranslation(["search", "requests", "cards"]);
  const { pad } = useKitSize();
  const words = useWords();
  const rating = useRating();
  const spoken = useSpoken();
  const aim = useAimTile();
  const { tiles, people } = section;
  const poster = (tile: TitleTile, width?: number) => {
    const gap = gapOf(tile);
    return (
      <PosterCard
        title={tile.title} width={width} note={gap ? t("requests:missingSeasons", { count: gap.count }) : tile.year ? String(tile.year) : undefined}
        picture={tile.poster} origin={originOf(tile)} rating={rating(tile.rating)} seen={tile.watched} progress={tile.progress} spoken={spoken(tile)}
        onPressIn={() => aim(tile)} onPress={() => onOpen(tile)} onLongPress={onHold ? () => onHold(tile) : undefined} holdLabel={t("cards:moreActions")}
      />
    );
  };
  const episode = (tile: TitleTile, width?: number) => (
    <WideCard title={tile.title} width={width} note={tile.episode} picture={tile.wide ?? tile.poster} origin={originOf(tile)} progress={tile.progress} onPressIn={() => aim(tile)} onPress={() => onOpen(tile)} onLongPress={onHold ? () => onHold(tile) : undefined} />
  );
  const face = (person: SearchPersonFound) => (
    <PersonCard name={person.name} note={person.meta.map(words).join(", ")} picture={person.photo} origin={`person:${person.id}`} onPress={() => onPerson(person.id)} />
  );
  let body;
  if (section.tab === "people") {
    body = whole
      ? <Grid items={people} keyOf={(one) => one.id} columns={3} min={120} rowGap={22} render={(one) => <View style={st.face}>{face(one)}</View>} />
      : <Rail items={people} keyOf={(one) => one.id} itemWidth={pad ? 112 : 92} gap={16} render={face} />;
  } else if (section.tab === "episodes") {
    body = whole
      ? <Grid items={tiles} keyOf={(tile) => tile.key} columns={2} min={250} rowGap={18} render={(tile, cell) => episode(tile, cell)} />
      : <Rail items={tiles} keyOf={(tile) => tile.key} itemWidth={pad ? 290 : 236} render={(tile) => episode(tile)} />;
  } else {
    body = whole
      ? <Grid items={tiles} keyOf={(tile) => tile.key} columns={3} min={130} rowGap={18} render={(tile, cell) => poster(tile, cell)} />
      : <Rail items={tiles} keyOf={(tile) => tile.key} itemWidth={pad ? 150 : 122} render={(tile) => poster(tile)} />;
  }
  return <Section title={title} more={onMore ? t("search:seeAll") : undefined} onMore={onMore}>{body}</Section>;
}

function Notice({ icon, text }: { icon: "hourglass-regular" | "magnifying_glass-regular" | "info-regular"; text: string }) {
  return <View style={st.notice} accessible accessibilityLabel={text}><Icon name={icon} size={16} tone="ink3" /><Txt kind="note" tone="ink2" style={st.grow}>{text}</Txt></View>;
}

const st = StyleSheet.create({
  state: { marginTop: 20 },
  lane: { flexGrow: 0, marginTop: 18 },
  facets: { gap: 8 },
  face: { alignItems: "center" },
  notice: { flexDirection: "row", alignItems: "center", gap: 10, marginBottom: 14 },
  grow: { flex: 1 },
});
