import type { OpenCardMetrics } from "@tentacle-tv/tv-core";
import type { CardModel } from "../cards/cardTypes";

/** La PISTE d'une rangée à cartes qui s'ouvrent : la même demande sur les deux téléviseurs (`OpenTrack`, `OpenTrack.android`). */
export interface OpenTrackProps {
  rowKey: string;
  cards: CardModel[];
  /** Combien de cartes l'échelonnement a libérées (`rowStage`). */
  shown: number;
  metrics: OpenCardMetrics;
  inset: number;
  /** La remise au début, sans animation : la piste l'y pose (`rowRewindPort`). */
  toStart: { current: () => void };
  /** Une carte prend le focus. Stable. */
  onItemFocus: (index: number, card: CardModel) => void;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
}

export const TRACK_VIEWPORT = 1920;
