import type { CardModel } from "../cards/cardTypes";

/** La PISTE d'une rangée de cartes qui ne s'ouvrent pas : la même demande sur les deux téléviseurs (`MediaTrack`, `MediaTrack.android`). */
export interface MediaTrackProps {
  rowKey: string;
  cards: CardModel[];
  /** Combien de cartes l'échelonnement a libérées (`rowStage`). */
  shown: number;
  /** Ce que l'écran montre de la rangée depuis son retrait. */
  head: number;
  variant: "landscape" | "poster";
  width: number;
  /** La hauteur d'une carte, légende comprise. */
  height: number;
  inset: number;
  /** Elle défile sous la barre repliée : ce qui y passe s'efface. */
  underRail: boolean;
  /** Les cartes clées par leur PLACE plutôt que par leur titre (les résultats d'une frappe). */
  recycleCards: boolean;
  /** La remise au début, sans animation : la piste l'y pose. */
  toStart: { current: () => void };
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  /** Stable. */
  onItemFocus: (index: number, focused: boolean, card: CardModel) => void;
}
