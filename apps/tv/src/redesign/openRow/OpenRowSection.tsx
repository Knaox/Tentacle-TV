import { createContext, memo, useCallback, useContext, useEffect, type ReactNode } from "react";
import type { LayoutChangeEvent } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { openFirstRowReveal, openRowReveal, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import type { CardModel } from "../cards/cardTypes";
import { FocusSection } from "../focus/FocusSection";
import { Rise } from "../motion/rise";
import { useRowRewindPort } from "../rows/rowRewindPort";
import { OpenRow } from "./OpenRow";
import { useOpenPagePlace } from "./OpenCardPage";

/**
 * Une rangée d'une page en rangées (l'Accueil, « Pour vous », une bibliothèque,
 * Ma liste, Mes favoris) — sa SECTION (`section:<rangée>`) qui se pose toujours
 * au même endroit (l'ancrage de la page, `useOpenPagePlace` ; la première laisse la page en haut si elle commence sous son nom) et la carte focalisée au retrait
 * (`rowRevealStart`), sa rangée qui s'ouvre (`OpenRow`), et sa place dite au
 * port des rangées (retour au début une fois sortie de l'écran). Dans une page qui
 * arrive morceau par morceau (`RiseGroup`), elle monte à son rang, sans fondu.
 */
/**
 * Où la section se pose dans la page, quand c'est la page qui le décide (des rangées
 * recyclées, `GroupRowsWindow`) : elle ne le mesure alors pas. `null` : pas encore su ;
 * `undefined`, sans fournisseur : elle se mesure.
 */
const RowTopContext = createContext<number | null | undefined>(undefined);
export const RowTopProvider = RowTopContext.Provider;

export const OpenRowSection = memo(function OpenRowSection({
  rowKey, title, count, cards, metrics, pending, accessory, stageRank, rank, onLayout, onPressCard, onLongPressCard, onFocusCard, onNearEnd,
}: {
  rowKey: string;
  title: string;
  count?: number | string;
  cards: CardModel[];
  metrics: OpenCardMetrics;
  pending?: boolean;
  accessory?: ReactNode;
  /** Sa place dans une page échelonnée (`rowStage`), et son rang parmi les sections de la page (`pageSections`). */
  stageRank?: number;
  rank?: number;
  onLayout?: (event: LayoutChangeEvent) => void;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onFocusCard?: (card: CardModel) => void;
  onNearEnd?: () => void;
}) {
  const rewind = useRowRewindPort();
  const { anchorTop, firstTop, onFirstRow } = useOpenPagePlace();
  const reveal = rank === 0 ? openFirstRowReveal(firstTop, anchorTop) : openRowReveal(anchorTop);
  const place = useCallback((y: number, height: number) => {
    rewind?.layout(rowKey, y, height);
    if (rank === 0) onFirstRow(y);
  }, [rewind, rowKey, rank, onFirstRow]);
  const layout = useCallback(
    (event: LayoutChangeEvent) => {
      onLayout?.(event);
      const { y, height } = event.nativeEvent.layout;
      place(y, height);
    },
    [onLayout, place],
  );
  const top = useContext(RowTopContext);
  const { rowHeight } = metrics;
  useEffect(() => {
    if (typeof top === "number") place(top, rowHeight);
  }, [top, place, rowHeight]);
  return (
    <FocusSection focusKey={`section:${rowKey}`} reveal={reveal} rowRevealStart onLayout={top === undefined ? layout : undefined}>
      <Rise index={rank ?? 0} solid>
        <OpenRow
          rowKey={rowKey}
          title={title}
          count={count}
          cards={cards}
          metrics={metrics}
          inset={TV_STAGE.contentLeft}
          stageRank={stageRank ?? rank}
          rank={rank}
          pending={pending}
          accessory={accessory}
          onPressCard={onPressCard}
          onLongPressCard={onLongPressCard}
          onFocusCard={onFocusCard}
          onNearEnd={onNearEnd}
        />
      </Rise>
    </FocusSection>
  );
});
