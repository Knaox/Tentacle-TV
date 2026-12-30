import { memo, useCallback } from "react";
import { FocusSection } from "../../focus/FocusSection";
import type { CardModel } from "../../cards/cardTypes";
import { useOpenCardMetrics } from "../../openRow/OpenCardPage";
import { OpenRow } from "../../openRow/OpenRow";
import { DETAIL_LEFT } from "./detailLayout";
import { useStageTop } from "./DetailStage";

/**
 * Une rangée d'affiches d'une fiche ou d'une personne : la carte qui S'OUVRE,
 * la même que l'Accueil (`OpenRow`), focalisée au bord gauche de la colonne.
 * `top` : où la rangée se pose à l'écran, pour la bande-annonce de sa carte.
 */
export const DetailCardRow = memo(function DetailCardRow({ rowKey, section, title, note, cards, top, rank, onPressCard, onLongPressCard, onFocusCard }: {
  /** Ses cartes : `<rowKey>:<index>`. */
  rowKey: string;
  /** Sa section, pour HAUT et BAS (`detail:saga`…). */
  section: string;
  title: string;
  /** À côté du titre : « Collection de 8 films, 2 vus ». */
  note?: string;
  cards: CardModel[];
  top: number;
  rank?: number;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onFocusCard?: (card: CardModel) => void;
}) {
  const metrics = useOpenCardMetrics();
  const setStageTop = useStageTop();
  const focused = useCallback(
    (card: CardModel) => {
      setStageTop(top);
      onFocusCard?.(card);
    },
    [setStageTop, top, onFocusCard],
  );
  return (
    <FocusSection focusKey={section} rowRevealStart>
      <OpenRow
        rowKey={rowKey}
        title={title}
        count={note}
        cards={cards}
        metrics={metrics}
        inset={DETAIL_LEFT}
        stageRank={rank}
        onPressCard={onPressCard}
        onLongPressCard={onLongPressCard}
        onFocusCard={focused}
      />
    </FocusSection>
  );
});
