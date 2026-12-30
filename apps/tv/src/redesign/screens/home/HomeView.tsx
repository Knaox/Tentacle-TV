import { memo, useCallback, useMemo } from "react";
import { ScrollView, StyleSheet, View, type LayoutChangeEvent, type NativeScrollEvent, type NativeSyntheticEvent } from "react-native";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import { HOME_LOADING_KEY, OPEN_PAGE, openPageBottomRoom, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import type { CardModel } from "../../cards/cardTypes";
import { Chip } from "../../controls/Chip";
import { FocusTarget } from "../../focus/FocusTarget";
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
import { useWideRowHeight, WideRowSection } from "../../openRow/WideRowSection";
import { useRowRewindPort } from "../../rows/rowRewindPort";
import { RowStageProvider } from "../../rows/rowStage";
import { ScreenReveal } from "../../motion/ScreenReveal";
import { useRowsUnderOpening } from "../../motion/useRowsUnderOpening";
import { StatusPanel, type StatusPanelProps } from "../shared/StatusPanel";
import { useForcedFocusReveal } from "../shared/useForcedFocusReveal";

/**
 * L'accueil (Apple TV, Android TV), d'après l'artefact « Mue TV » (`home`) : la
 * SCÈNE — l'image du titre visé, son texte, et la bande des cinq reprises qui la
 * commande, vignette par vignette (`HeroScene`) —, puis les rangées, dans
 * l'ordre de la mise en page du compte. Le titre de la scène donne sa COULEUR à
 * toute la page (`SceneProvider`), en un seul fondu avec son image.
 *
 * Une rangée d'affiches : la carte focalisée s'ouvre en 16:9 au bord gauche, sa
 * bande-annonce se joue derrière elle. Une rangée de vignettes (« Déjà vu ») :
 * elles ne s'ouvrent pas. Toutes se posent au même endroit ; ce qui est au-dessus
 * de la rangée focalisée s'efface ; ce qui est loin d'elle n'est pas monté
 * (`PageRows`). La navigation flotte à gauche.
 *
 * `filter` : la pastille du filtre de plateformes du compte, posée sur la
 * rangée `filterRowKey` (`useRecoFilterChipRow`). Un appui la retire.
 *
 * Clés de focus : `hero:primary` (la première vignette) puis `hero:<n>`,
 * `<rangée>:<index>` pour les cartes, `filter:remove`, `status:primary`,
 * `status:secondary`, et `nav:<entrée>`. Sections : `section:hero`,
 * `section:<rangée>`.
 */

export interface HomeRowModel {
  key: string;
  title: string;
  /** Des affiches qui s'ouvrent, ou des vignettes 16:9. */
  variant: "landscape" | "poster";
  cards: CardModel[];
}

export interface HomeViewProps {
  nav: NavRailProps;
  hero: HeroModel | null;
  rows: HomeRowModel[];
  status?: StatusPanelProps | null;
  holdFocus?: boolean;
  filter?: { label: string } | null;
  filterRowKey?: string | null;
  onRemoveFilter?: () => void;
  /** OK sur une vignette de la bande : la reprise, ou la fiche. */
  onPressHero?: (index: number) => void;
  /** OK maintenu : le grand panneau du titre. */
  onLongPressHero?: (index: number) => void;
  onPressCard?: (rowKey: string, card: CardModel) => void;
  onLongPressCard?: (rowKey: string, card: CardModel) => void;
}

const FIRST_ROW = SCENE_RANK + 1;

export const HomeView = memo(function HomeView({
  nav, hero, rows, status, holdFocus = false, filter, filterRowKey, onRemoveFilter, onPressHero, onLongPressHero, onPressCard, onLongPressCard,
}: HomeViewProps) {
  const { t } = useTranslation();
  const loadingLabel = t("common:loading");
  const { scrollRef, sectionLayout, onViewportLayout } = useForcedFocusReveal(undefined, OPEN_PAGE.anchorTop);
  const rewind = useRowRewindPort();
  const metrics = useOpenCardMetrics();
  const wideHeight = useWideRowHeight();
  // La scène d'abord, puis les rangées, une par image.
  const released = useRowsAfterScene({ shown: !status && !holdFocus, scene: hero !== null, rows: rows.length });
  // Sous l'ouverture du démarrage, celle qui affleure seulement ; les autres une fois l'ouverture partie.
  const limit = Math.min(released, useRowsUnderOpening(rows.length));
  const scrollContent = useMemo(() => ({ paddingTop: hero ? 0 : SCENE.bareTop, paddingBottom: openPageBottomRoom(metrics) }), [hero, metrics]);
  const heightOf = useCallback((row: HomeRowModel) => (row.variant === "poster" ? metrics.rowHeight : wideHeight), [metrics, wideHeight]);
  const handleScroll = useCallback(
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
        {holdFocus && status ? <StatusPanel {...status} held /> : null}
        <ScreenReveal ready={!holdFocus}>
          {holdFocus ? null : status ? (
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
                    onScroll={handleScroll}
                    scrollEventThrottle={32}
                  >
                    {hero ? <HeroScene hero={hero} onPress={onPressHero} onLongPress={onLongPressHero} /> : null}
                    <PageRows
                      rows={rows}
                      firstRank={FIRST_ROW}
                      limit={limit}
                      heightOf={heightOf}
                      render={(row, rank, index) => (
                        <HomeRow
                          row={row}
                          rank={rank}
                          stageRank={index}
                          metrics={metrics}
                          filterLabel={filter && row.key === filterRowKey ? filter.label : undefined}
                          onLayout={sectionLayout(row.key, row.key === filterRowKey ? [row.key, "filter"] : [row.key])}
                          onRemoveFilter={onRemoveFilter}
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
        </ScreenReveal>
        {holdFocus ? (
          <FocusTarget focusKey={HOME_LOADING_KEY} style={styles.anchor} accessibilityLabel={loadingLabel}>
            {() => null}
          </FocusTarget>
        ) : null}
      </View>
    </SceneProvider>
  );
});

type RowHandler = (rowKey: string, card: CardModel) => void;

/** Une rangée, mémoïsée sur son modèle : la scène qui change de titre ne la redessine pas. */
const HomeRow = memo(function HomeRow({ row, rank, stageRank, metrics, filterLabel, onLayout, onRemoveFilter, onPressCard, onLongPressCard }: {
  row: HomeRowModel;
  rank: number;
  stageRank: number;
  metrics: OpenCardMetrics;
  filterLabel?: string;
  onLayout: (event: LayoutChangeEvent) => void;
  onRemoveFilter?: () => void;
  onPressCard?: RowHandler;
  onLongPressCard?: RowHandler;
}) {
  const key = row.key;
  const press = useCallback((card: CardModel) => onPressCard?.(key, card), [onPressCard, key]);
  const longPress = useCallback((card: CardModel) => onLongPressCard?.(key, card), [onLongPressCard, key]);
  const common = {
    rowKey: key,
    title: row.title,
    cards: row.cards,
    rank,
    stageRank,
    accessory: filterLabel ? <Chip label={filterLabel} trailingIcon="close" size="md" selected focusKey="filter:remove" onPress={onRemoveFilter} /> : undefined,
    onLayout,
    onPressCard: onPressCard ? press : undefined,
    onLongPressCard: onLongPressCard ? longPress : undefined,
  };
  return row.variant === "landscape" ? <WideRowSection {...common} /> : <OpenRowSection {...common} metrics={metrics} />;
});

const styles = StyleSheet.create({
  anchor: { position: "absolute", left: TV_STAGE.contentLeft, top: TV_STAGE.hero.top, width: 24, height: 24 },
  root: { flex: 1 },
  // Jamais coupée : quand la page recule sous un volet, ses rangées continuent jusqu'au bord de l'écran.
  fill: { flex: 1, overflow: "visible" },
});
