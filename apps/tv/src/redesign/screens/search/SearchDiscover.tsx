import { memo, useCallback } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { Chip } from "../../controls/Chip";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { ListRow } from "../../list/ListRow";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { useForcedFocusReveal } from "../shared/useForcedFocusReveal";
import { RESULTS_CLIP, RESULTS_WIDTH, SEARCH_TOP, type SearchDiscoverModel } from "./searchViewModel";

/**
 * Ce que montre la recherche quand elle n'a pas de résultats à montrer — et
 * qui n'est jamais une impasse : les recherches récentes, une ligne chacune
 * (un appui les relance), et les genres de la bibliothèque à parcourir, avec
 * ce qu'ils couvrent. `empty` : la saisie n'a rien trouvé, la même page le dit
 * en tête ; sans rien de récent, c'est ce que le moteur comprend (un titre, un
 * acteur, un genre, une faute de frappe) qui ouvre la page. Clés :
 * `recent:0`…, `genre:0`… ; les deux groupes sont des sections
 * (`section:recent`, `section:genre`) : HAUT / BAS de l'un à l'autre au plus
 * proche, et d'une ligne à la suivante.
 */

const GROUP_REVEAL: FocusSectionReveal = { mode: "nearest" };

const Recent = memo(function Recent({ query, index, onPick }: { query: string; index: number; onPick?: (query: string) => void }) {
  const press = useCallback(() => onPick?.(query), [onPick, query]);
  return <ListRow focusKey={`recent:${index}`} icon="history" title={query} onPress={press} />;
});

export const SearchDiscover = memo(function SearchDiscover({
  discover,
  empty,
  onPickRecent,
  onPickGenre,
}: {
  discover: SearchDiscoverModel;
  empty: boolean;
  onPickRecent?: (query: string) => void;
  onPickGenre?: (name: string) => void;
}) {
  const { ink, ink2 } = useSkin();
  const { scrollRef, sectionLayout, onViewportLayout } = useForcedFocusReveal();
  const headed = empty || discover.recents.length === 0;
  return (
    <ScrollView
      ref={scrollRef}
      style={styles.fill}
      contentContainerStyle={styles.content}
      showsVerticalScrollIndicator={false}
      onLayout={onViewportLayout}
    >
      {headed ? (
        <View style={styles.head}>
          <Text style={[text.d2, { color: ink }]} numberOfLines={2}>{discover.title}</Text>
          <Text style={[text.body, { color: ink2 }]}>{discover.hint}</Text>
        </View>
      ) : null}
      {discover.recents.length > 0 ? (
        <FocusSection focusKey="section:recent" reveal={GROUP_REVEAL} style={styles.recents} onLayout={sectionLayout("recent", ["recent"])}>
          <Text style={[text.d3, styles.recentTitle, { color: ink }]}>{discover.recentsTitle}</Text>
          {discover.recents.map((query, index) => (
            <Recent key={query} query={query} index={index} onPick={onPickRecent} />
          ))}
        </FocusSection>
      ) : null}
      {discover.genres.length > 0 ? (
        <FocusSection focusKey="section:genre" reveal={GROUP_REVEAL} onLayout={sectionLayout("genre", ["genre"])}>
          <Text style={[text.d3, { color: ink }]}>{discover.genresTitle}</Text>
          <View style={styles.chips}>
            {discover.genres.map((genre, index) => (
              <Chip
                key={genre.name}
                label={genre.name}
                detail={genre.detail}
                focusKey={`genre:${index}`}
                onPress={onPickGenre ? () => onPickGenre(genre.name) : undefined}
              />
            ))}
          </View>
        </FocusSection>
      ) : null}
    </ScrollView>
  );
});

const styles = StyleSheet.create({
  fill: { flex: 1 },
  content: { paddingTop: SEARCH_TOP, paddingLeft: RESULTS_CLIP, paddingRight: TV_STAGE.safe.x, paddingBottom: 160 },
  head: { gap: 14, marginBottom: 44, maxWidth: RESULTS_WIDTH },
  recents: { width: RESULTS_WIDTH, marginBottom: 44 },
  recentTitle: { marginBottom: 12 },
  chips: { flexDirection: "row", flexWrap: "wrap", gap: 16, marginTop: 22 },
});
