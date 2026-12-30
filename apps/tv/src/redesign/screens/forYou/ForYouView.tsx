import { memo, useCallback, useMemo } from "react";
import { ScrollView, StyleSheet, View, type LayoutChangeEvent, type NativeScrollEvent, type NativeSyntheticEvent } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { OPEN_PAGE, openPageBottomRoom, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import type { CardModel } from "../../cards/cardTypes";
import { Chip } from "../../controls/Chip";
import { HeroScene, SCENE_RANK } from "../../hero/HeroScene";
import type { HeroModel } from "../../hero/heroTypes";
import { SCENE } from "../../hero/sceneLayout";
import { SceneBackground, SceneProvider } from "../../hero/SceneProvider";
import { useRowsAfterScene } from "../../hero/useRowsAfterScene";
import { PageBody } from "../../motion/PageBody";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { OpenCardPage, useOpenCardMetrics } from "../../openRow/OpenCardPage";
import { OpenRowSection } from "../../openRow/OpenRowSection";
import { PageRows } from "../../openRow/PageRows";
import { useRowRewindPort } from "../../rows/rowRewindPort";
import { RowStageProvider } from "../../rows/rowStage";
import { StatusPanel, type StatusPanelProps } from "../shared/StatusPanel";
import { useForcedFocusReveal } from "../shared/useForcedFocusReveal";
import { ForYouNotice, type ForYouNoticeModel } from "./ForYouNotice";
import { TIME_BUDGET_HEIGHT, TIME_PICK_ROW, TimeBudget, type TimeBudgetModel } from "./TimeBudget";

/**
 * « Pour vous » (artefact « Mue TV », `reco`) : la SCÈNE de cinq suggestions,
 * chacune avec son pourcentage et sa raison dans la couleur vive ; « Combien de
 * temps avez-vous ? » (`TimeBudget`) ; puis les étagères dans l'ordre du moteur,
 * la raison de chaque titre dans sa carte ouverte. La scène donne sa couleur à
 * toute la page.
 *
 * Contrat — tout arrive résolu (`ForYouRedesign`). Sections : `section:hero`,
 * `section:time`, `section:timePick`, `section:<étagère>` ; chaque étagère se
 * pose toujours au même endroit et revient au début une fois sortie de l'écran.
 */

export interface ForYouShelfModel {
  key: string;
  title: string;
  /** À côté du titre (« À demander »). */
  note?: string;
  cards: CardModel[];
}

export interface ForYouFilterModel {
  /** « Netflix · Disney+ » (noms de marque, sans traduction). */
  label: string;
}

export interface ForYouViewProps {
  nav: NavRailProps;
  hero: HeroModel | null;
  notice?: ForYouNoticeModel | null;
  time?: TimeBudgetModel | null;
  shelves: ForYouShelfModel[];
  filter?: ForYouFilterModel | null;
  status?: StatusPanelProps | null;
  /** OK sur une vignette de la bande : la fiche. */
  onPressHero?: (index: number) => void;
  /** OK maintenu : le grand panneau d'une recommandation. */
  onLongPressHero?: (index: number) => void;
  onPressPick?: (index: number) => void;
  onLongPressPick?: (index: number) => void;
  onRemoveFilter?: () => void;
  onPressCard?: (shelfKey: string, card: CardModel) => void;
  onLongPressCard?: (shelfKey: string, card: CardModel) => void;
}

const LEFT = TV_STAGE.contentLeft;
const NOTICE_WIDTH = 1920 - LEFT - 56;
const TIME_RANK = SCENE_RANK + 1;
const FIRST_SHELF = TIME_RANK + 1;

export const ForYouView = memo(function ForYouView({
  nav, hero, notice, time, shelves, filter, status, onPressHero, onLongPressHero, onPressPick, onLongPressPick, onRemoveFilter, onPressCard, onLongPressCard,
}: ForYouViewProps) {
  const { scrollRef, sectionLayout, onViewportLayout } = useForcedFocusReveal(undefined, OPEN_PAGE.anchorTop);
  const rewind = useRowRewindPort();
  const metrics = useOpenCardMetrics();
  // La scène d'abord, puis la glissière, puis les étagères, une par image.
  const released = useRowsAfterScene({ shown: !status, scene: hero !== null, rows: shelves.length + 1 });
  const scrollContent = useMemo(() => ({ paddingTop: hero ? 0 : SCENE.bareTop, paddingBottom: openPageBottomRoom(metrics) }), [hero, metrics]);
  const heightOf = useCallback(() => metrics.rowHeight, [metrics]);
  const onScroll = useCallback(
    (event: NativeSyntheticEvent<NativeScrollEvent>) => {
      const { contentOffset, layoutMeasurement } = event.nativeEvent;
      rewind?.scroll(contentOffset.y, layoutMeasurement.height);
    },
    [rewind],
  );
  return (
    <SceneProvider hero={hero}>
      <View style={styles.root}>
        <SceneBackground />
        {status ? (
          <StatusPanel {...status} />
        ) : (
          <PageBody pushed={nav.expanded}>
            <RowStageProvider>
              <OpenCardPage>
                <ScrollView
                  ref={scrollRef}
                  style={styles.fill}
                  contentContainerStyle={scrollContent}
                  showsVerticalScrollIndicator={false}
                  onLayout={onViewportLayout}
                  onScroll={onScroll}
                  scrollEventThrottle={32}
                >
                  {hero ? <HeroScene hero={hero} onPress={onPressHero} onLongPress={onLongPressHero} /> : null}
                  {notice ? (
                    <View style={styles.notice}>
                      <ForYouNotice notice={notice} width={NOTICE_WIDTH} />
                    </View>
                  ) : null}
                  {time ? (
                    released > 0 ? (
                      <TimeBudget model={time} rank={TIME_RANK} onLayout={sectionLayout("time", ["time", TIME_PICK_ROW])} onPressPick={onPressPick} onLongPressPick={onLongPressPick} />
                    ) : (
                      <View style={styles.time} />
                    )
                  ) : null}
                  <PageRows
                    rows={shelves}
                    firstRank={FIRST_SHELF}
                    limit={released - 1}
                    heightOf={heightOf}
                    render={(shelf, rank, index) => (
                      <Shelf
                        shelf={shelf}
                        rank={rank}
                        stageRank={index}
                        metrics={metrics}
                        filterLabel={index === 0 && filter ? filter.label : undefined}
                        onRemoveFilter={onRemoveFilter}
                        onLayout={sectionLayout(shelf.key, index === 0 ? [shelf.key, "filter"] : [shelf.key])}
                        onPressCard={onPressCard}
                        onLongPressCard={onLongPressCard}
                      />
                    )}
                  />
                </ScrollView>
              </OpenCardPage>
            </RowStageProvider>
          </PageBody>
        )}
        <NavRail {...nav} />
      </View>
    </SceneProvider>
  );
});

type ShelfHandler = (shelfKey: string, card: CardModel) => void;

/** Une étagère, mémoïsée sur son modèle : la scène qui change de titre ne la redessine pas. */
const Shelf = memo(function Shelf({ shelf, rank, stageRank, metrics, filterLabel, onRemoveFilter, onLayout, onPressCard, onLongPressCard }: {
  shelf: ForYouShelfModel;
  rank: number;
  stageRank: number;
  metrics: OpenCardMetrics;
  filterLabel?: string;
  onRemoveFilter?: () => void;
  onLayout: (event: LayoutChangeEvent) => void;
  onPressCard?: ShelfHandler;
  onLongPressCard?: ShelfHandler;
}) {
  const key = shelf.key;
  const press = useCallback((card: CardModel) => onPressCard?.(key, card), [onPressCard, key]);
  const longPress = useCallback((card: CardModel) => onLongPressCard?.(key, card), [onLongPressCard, key]);
  return (
    <OpenRowSection
      rowKey={key}
      title={shelf.title}
      count={shelf.note}
      cards={shelf.cards}
      metrics={metrics}
      rank={rank}
      stageRank={stageRank}
      accessory={filterLabel ? <Chip label={filterLabel} trailingIcon="close" size="md" selected focusKey="filter:remove" onPress={onRemoveFilter} /> : undefined}
      onLayout={onLayout}
      onPressCard={onPressCard ? press : undefined}
      onLongPressCard={onLongPressCard ? longPress : undefined}
    />
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  // Jamais coupée : quand la page recule sous un volet, ses rangées continuent jusqu'au bord de l'écran.
  fill: { flex: 1, overflow: "visible" },
  time: { height: TIME_BUDGET_HEIGHT },
  notice: { marginLeft: LEFT, marginBottom: 40 },
});
