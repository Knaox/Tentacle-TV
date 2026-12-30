import { memo, useCallback, useMemo } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { isSearchLine } from "@tentacle-tv/tv-core";
import type { CardModel } from "../../cards/cardTypes";
import { Chip } from "../../controls/Chip";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { ListRow } from "../../list/ListRow";
import { MediaRow } from "../../rows/MediaRow";
import { RowHeader } from "../../rows/RowHeader";
import { RowStageProvider } from "../../rows/rowStage";
import { useForcedFocusReveal } from "../shared/useForcedFocusReveal";
import { PeopleRow, PosterRow } from "./ResultRows";
import { SearchTopHit } from "./SearchTopHit";
import {
  RESULTS_CLIP,
  RESULTS_WIDTH,
  SEARCH_TOP,
  type SearchFacetModel,
  type SearchPersonModel,
  type SearchSectionModel,
} from "./searchViewModel";

/**
 * Les résultats (artefact « Mue TV », `found`), de haut en bas : la grande ligne
 * du meilleur titre, la ligne de la personne, « Films et séries », « À
 * demander » ; puis ce que l'artefact ne montre pas et que l'app sait trouver
 * aussi, sous la même forme de rangée.
 *
 * Chaque section est une `FocusSection` (`section:<clé>`) : HAUT / BAS passe à
 * la voisine, et la section visée vient entière dans la colonne, en un seul
 * mouvement.
 */

/** Ce qui reste sous une section qu'on vient de viser : 66 points, comme l'artefact. */
const REVEAL: FocusSectionReveal = { mode: "nearest", margin: 66 };
/** Une vignette d'épisode : celle de l'artefact (`.wide`). */
const EPISODE_WIDTH = 414;

export interface SearchResultsProps {
  sections: SearchSectionModel[];
  onOpenTop?: () => void;
  onLongPressTop?: () => void;
  onPressCard?: (sectionKey: string, card: CardModel) => void;
  onLongPressCard?: (sectionKey: string, card: CardModel) => void;
  onOpenPerson?: (person: SearchPersonModel) => void;
  onOpenFacet?: (facet: SearchFacetModel) => void;
}

/** Le blanc au-dessus d'une section : 16 avant la personne, 34 avant les films, 44 ailleurs. */
function spaceAbove(key: SearchSectionModel["key"], index: number): number {
  if (index === 0) return 0;
  if (key === "person") return 16;
  return key === "titles" ? 34 : 44;
}

export const SearchResults = memo(function SearchResults({ sections, onOpenTop, onLongPressTop, onPressCard, onLongPressCard, onOpenPerson, onOpenFacet }: SearchResultsProps) {
  const { scrollRef, sectionLayout, onViewportLayout } = useForcedFocusReveal(66);
  // La place de chaque rangée d'affiches, de haut en bas : son tour quand une
  // réponse les renouvelle par échelons (Android TV, `useRenewedRow`).
  const ranks = useMemo(() => {
    const out = new Map<string, number>();
    for (const section of sections) if ("cards" in section) out.set(section.key, out.size);
    return out;
  }, [sections]);
  const pressEpisode = useCallback((card: CardModel) => onPressCard?.("episodes", card), [onPressCard]);
  const holdEpisode = useCallback((card: CardModel) => onLongPressCard?.("episodes", card), [onLongPressCard]);

  const drawn = (section: SearchSectionModel) => {
    switch (section.key) {
      case "top":
        return <View style={styles.line}><SearchTopHit top={section.top} onPress={onOpenTop} onLongPress={onLongPressTop} /></View>;
      case "person":
        return (
          <View style={styles.line}>
            <ListRow focusKey="person" icon="user" title={section.person.name} note={section.person.detail} chevron onPress={() => onOpenPerson?.(section.person)} />
          </View>
        );
      case "people":
        return <PeopleRow title={section.title} count={section.count} people={section.people} onOpen={onOpenPerson} />;
      case "episodes":
        return (
          <MediaRow
            rowKey="episodes"
            title={section.title}
            cards={section.cards}
            variant="landscape"
            cardWidth={EPISODE_WIDTH}
            inset={RESULTS_CLIP}
            onPressCard={pressEpisode}
            onLongPressCard={holdEpisode}
          />
        );
      case "facets":
        return (
          <View style={styles.line}>
            <RowHeader title={section.title} inset={0} />
            <View style={styles.chips}>
              {section.facets.map((facet, index) => (
                <Chip key={`${facet.kind}:${facet.name}`} label={facet.name} detail={facet.detail} focusKey={`facets:${index}`} onPress={() => onOpenFacet?.(facet)} />
              ))}
            </View>
          </View>
        );
      default:
        return (
          <PosterRow
            sectionKey={section.key}
            rank={ranks.get(section.key)}
            title={section.title}
            count={section.count}
            cards={section.cards}
            onPressCard={onPressCard}
            onLongPressCard={onLongPressCard}
          />
        );
    }
  };

  return (
    <RowStageProvider>
      <ScrollView ref={scrollRef} contentContainerStyle={styles.content} showsVerticalScrollIndicator={false} onLayout={onViewportLayout}>
        {sections.map((section, index) => (
          <FocusSection
            key={section.key}
            focusKey={`section:${section.key}`}
            reveal={REVEAL}
            rowReveal={!isSearchLine(section.key) && section.key !== "facets"}
            style={{ marginTop: spaceAbove(section.key, index) }}
            onLayout={sectionLayout(section.key, [section.key])}
          >
            {drawn(section)}
          </FocusSection>
        ))}
      </ScrollView>
    </RowStageProvider>
  );
});

const styles = StyleSheet.create({
  content: { paddingTop: SEARCH_TOP, paddingBottom: 90 },
  line: { width: RESULTS_WIDTH + RESULTS_CLIP, paddingLeft: RESULTS_CLIP },
  chips: { flexDirection: "row", flexWrap: "wrap", gap: 16 },
});
