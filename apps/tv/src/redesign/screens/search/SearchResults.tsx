import { memo, useCallback, useMemo } from "react";
import { ScrollView, StyleSheet, Text, View, type LayoutChangeEvent } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import type { CardModel } from "../../cards/cardTypes";
import { useCardMetrics } from "../../cards/cardSizeMode";
import { Chip } from "../../controls/Chip";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { RENDER } from "../../render/renderProfile";
import { MediaRow } from "../../rows/MediaRow";
import { RowStageProvider, useRenewedRow } from "../../rows/rowStage";
import { renewalHead } from "@tentacle-tv/tv-core";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { useForcedFocusReveal } from "../shared/useForcedFocusReveal";
import { PeopleRow } from "./PeopleRow";
import { SearchNotice } from "./SearchNotice";
import { SearchTopHit } from "./SearchTopHit";
import {
  RESULTS_CLIP,
  RESULTS_LEFT,
  RESULTS_WIDTH,
  SEARCH_TOP,
  type SearchFacetModel,
  type SearchNoticeModel,
  type SearchPersonModel,
  type SearchSectionModel,
} from "./searchViewModel";

/**
 * Les résultats, en rangées, dans l'ordre de `tvSearchSections` : la grande
 * ligne du meilleur résultat, puis la catégorie de ce résultat, puis les
 * autres (films, séries, collections en affiches ; personnes en portraits ;
 * épisodes en 16:9 ; genres et studios en pastilles). Une réponse périmée —
 * celle d'une frappe précédente — reste lisible, atténuée.
 *
 * Chaque rangée est une SECTION (`FocusSection`, clé `section:<rangée>`) :
 * HAUT / BAS passe à la voisine, au plus proche, et la rangée focalisée vient
 * entière dans la colonne, en un seul mouvement.
 */

const ROW_REVEAL: FocusSectionReveal = { mode: "nearest" };

/** La largeur d'une vignette d'épisode dans les résultats, à la taille normale. */
const EPISODE_WIDTH = 340;

export interface SearchResultsProps {
  notice: SearchNoticeModel | null;
  stale: boolean;
  sections: SearchSectionModel[];
  onOpenTop?: () => void;
  onFocusTop?: (focused: boolean) => void;
  onPressCard?: (sectionKey: string, card: CardModel) => void;
  onLongPressCard?: (sectionKey: string, card: CardModel) => void;
  onFocusCard?: (sectionKey: string, card: CardModel) => void;
  onOpenPerson?: (person: SearchPersonModel) => void;
  onOpenFacet?: (facet: SearchFacetModel) => void;
}

const STALE_OPACITY = 0.45;

/** Ce que la piste des résultats montre, d'affiches ou de vignettes d'épisodes (`renewalHead`). */
const RESULTS_TRACK = 1920 - RESULTS_LEFT;
const headOf = (cardWidth: number) => renewalHead(RESULTS_TRACK, cardWidth + TV_STAGE.row.gap);

export const SearchResults = memo(function SearchResults({
  notice,
  stale,
  sections,
  onOpenTop,
  onFocusTop,
  onPressCard,
  onLongPressCard,
  onFocusCard,
  onOpenPerson,
  onOpenFacet,
}: SearchResultsProps) {
  const { scrollRef, sectionLayout, onViewportLayout } = useForcedFocusReveal();
  const dim = stale ? styles.stale : null;
  // La place de chaque rangée de cartes, de haut en bas : son tour quand une
  // réponse les renouvelle par échelons (Android TV, `useRenewedRow`).
  const ranks = useMemo(() => {
    const out = new Map<string, number>();
    for (const section of sections) if ("cards" in section) out.set(section.key, out.size);
    return out;
  }, [sections]);
  return (
    <RowStageProvider>
      <ScrollView
        ref={scrollRef}
        style={styles.fill}
        contentContainerStyle={styles.content}
        showsVerticalScrollIndicator={false}
        onLayout={onViewportLayout}
      >
        {notice ? (
          <View style={[styles.notice, dim]}>
            <SearchNotice notice={notice} />
          </View>
        ) : null}
        {sections.map((section) => {
          const layout = sectionLayout(section.key, [section.key]);
          switch (section.key) {
            case "top":
              return (
                <FocusSection key="top" focusKey="section:top" reveal={ROW_REVEAL} style={[styles.top, dim]} onLayout={layout}>
                  <SearchTopHit
                    top={section.top}
                    label={section.label}
                    width={RESULTS_WIDTH}
                    onPress={onOpenTop}
                    onFocusChange={onFocusTop}
                  />
                </FocusSection>
              );
            case "people":
              return (
                <FocusSection key="people" focusKey="section:people" reveal={ROW_REVEAL} style={dim} onLayout={layout}>
                  <PeopleRow title={section.title} people={section.people} inset={RESULTS_CLIP} onOpen={onOpenPerson} />
                </FocusSection>
              );
            case "facets":
              return (
                <FocusSection key="facets" focusKey="section:facets" reveal={ROW_REVEAL} style={[styles.facets, dim]} onLayout={layout}>
                  <Text style={text.rowTitle} numberOfLines={1}>{section.title}</Text>
                  <View style={styles.chips}>
                    {section.facets.map((facet, index) => (
                      <Chip
                        key={RENDER.recycleResultCards ? index : `${facet.kind}:${facet.name}`}
                        label={facet.name}
                        detail={facet.detail}
                        focusKey={`facets:${index}`}
                        onPress={onOpenFacet ? () => onOpenFacet(facet) : undefined}
                      />
                    ))}
                  </View>
                </FocusSection>
              );
            default:
              return (
                <ResultRow
                  key={section.key}
                  sectionKey={section.key}
                  rank={ranks.get(section.key)}
                  title={section.title}
                  cards={section.cards}
                  count={section.count}
                  stale={stale}
                  onLayout={layout}
                  onPressCard={onPressCard}
                  onLongPressCard={onLongPressCard}
                  onFocusCard={onFocusCard}
                />
              );
          }
        })}
      </ScrollView>
    </RowStageProvider>
  );
});

type SectionHandler = (sectionKey: string, card: CardModel) => void;

/**
 * Une rangée de résultats, ses gestionnaires liés à SA section une fois pour
 * toutes : une frappe qui redessine les résultats ne redessine pas une rangée
 * dont les cartes n'ont pas changé, ni ses cartes.
 */
const ResultRow = memo(function ResultRow({
  sectionKey,
  rank,
  title,
  cards,
  count,
  stale,
  onLayout,
  onPressCard,
  onLongPressCard,
  onFocusCard,
}: {
  sectionKey: string;
  /** Sa place parmi les rangées de cartes (renouvellement échelonné). */
  rank?: number;
  title: string;
  cards: CardModel[];
  count?: string;
  stale: boolean;
  onLayout: (event: LayoutChangeEvent) => void;
  onPressCard?: SectionHandler;
  onLongPressCard?: SectionHandler;
  onFocusCard?: SectionHandler;
}) {
  const press = useMemo(() => (onPressCard ? (card: CardModel) => onPressCard(sectionKey, card) : undefined), [onPressCard, sectionKey]);
  const longPress = useMemo(() => (onLongPressCard ? (card: CardModel) => onLongPressCard(sectionKey, card) : undefined), [onLongPressCard, sectionKey]);
  // Les cartes à la taille réglée — les vignettes d'épisodes suivent le même facteur.
  const metrics = useCardMetrics();
  const episodes = sectionKey === "episodes";
  const cardWidth = episodes ? Math.round(EPISODE_WIDTH * metrics.scale) : metrics.poster.width;
  // À l'écran d'abord, le reste par échelons ; parcourue, sa suite passe devant.
  const { shown, demand } = useRenewedRow(rank, cards, headOf(cardWidth));
  const focus = useCallback((card: CardModel) => {
    demand();
    onFocusCard?.(sectionKey, card);
  }, [demand, onFocusCard, sectionKey]);
  const { ink3 } = useSkin();
  const accessory = useMemo(() => (count ? <Text style={[styles.count, { color: ink3 }]}>{count}</Text> : undefined), [count, ink3]);
  return (
    <FocusSection focusKey={`section:${sectionKey}`} reveal={ROW_REVEAL} style={stale ? styles.stale : null} onLayout={onLayout}>
      <MediaRow
        rowKey={sectionKey}
        title={title}
        cards={shown as CardModel[]}
        variant={episodes ? "landscape" : "poster"}
        cardWidth={episodes ? cardWidth : undefined}
        inset={RESULTS_CLIP}
        recycleCards={RENDER.recycleResultCards}
        accessory={accessory}
        onPressCard={press}
        onLongPressCard={longPress}
        onFocusCard={focus}
      />
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  fill: { flex: 1 },
  content: { paddingTop: SEARCH_TOP, paddingBottom: 200 },
  stale: { opacity: STALE_OPACITY },
  notice: { paddingLeft: RESULTS_CLIP, marginBottom: 26 },
  top: { paddingLeft: RESULTS_CLIP, marginBottom: 44 },
  facets: { paddingLeft: RESULTS_CLIP, paddingRight: TV_STAGE.safe.x, marginBottom: TV_STAGE.row.spacing },
  chips: { flexDirection: "row", flexWrap: "wrap", gap: 16, marginTop: TV_STAGE.row.titleGap },
  count: { ...fonts.text[500], fontSize: 25 },
});
