import { EMPTY_MARKERS, type CardModel } from "../cards/cardTypes";

/**
 * Les affiches FANTÔMES d'une rangée en attente, sur Android TV : les vues mêmes
 * de ses cartes, vides. Ses titres arrivés, chacune prend le sien ; une rangée
 * recyclée ne crée ni ne détruit rien, chargée ou non. De quoi remplir l'écran à
 * la plus petite taille de carte.
 */
export const GHOST_CARDS: CardModel[] = Array.from({ length: 9 }, (_, i) => ({ id: `ghost:${i}`, title: "", markers: EMPTY_MARKERS, ghost: true }));
