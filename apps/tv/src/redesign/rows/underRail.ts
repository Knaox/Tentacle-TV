import { OPEN_CARD_PAST_OPACITY } from "@tentacle-tv/tv-core";

/**
 * Le bord GAUCHE d'une cellule à l'écran : entière à sa colonne, disparue une
 * fois sous les pictogrammes de la barre (de 67 à 101). Le bord droit ne disait
 * rien d'une vignette large restée à cheval — quatrième d'une rangée visée, la
 * première s'arrête à 96 —, et les pictogrammes se lisaient sur elle.
 */
export const GONE_AT = 80;
export const WHOLE_AT = 150;

/** La même règle, pour la piste native d'Android TV (`CullingTrack`, `underRail`). */
export const UNDER_RAIL = [GONE_AT, WHOLE_AT, OPEN_CARD_PAST_OPACITY] as const;
