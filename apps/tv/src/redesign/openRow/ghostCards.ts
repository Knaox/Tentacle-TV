import { EMPTY_MARKERS, type CardModel } from "../cards/cardTypes";

/**
 * Les affiches FANTÔMES d'une rangée en attente, sur Android TV : les vues mêmes
 * de ses cartes, vides. Ses titres arrivés, chacune prend le sien ; une rangée
 * recyclée ne crée ni ne détruit rien, chargée ou non. De quoi remplir l'écran à
 * la plus petite taille de carte.
 *
 * Elles prennent le focus comme les autres : la flèche tenue n'attend pas le réseau,
 * et la carte s'ouvre quand son titre arrive. Surtout, jamais une vue recyclée ne se
 * VERROUILLE (`tvFocusable: false`) : un guide de focus peut la viser encore, et
 * react-native-tvos boucle à l'infini sur une destination qui se refuse (l'app
 * plantait au retour du volet des filtres, nav-golden `bibliotheque-filtrer-genres`).
 */
export const GHOST_CARDS: CardModel[] = Array.from({ length: 9 }, (_, i) => ({ id: `ghost:${i}`, title: "", markers: EMPTY_MARKERS, ghost: true }));

/** Celles d'une rangée dont on sait déjà combien de titres viendront : jamais plus, le focus ne tombera pas dans le vide. */
export function ghostCards(titles: number | undefined): CardModel[] {
  return titles === undefined || titles >= GHOST_CARDS.length ? GHOST_CARDS : GHOST_CARDS.slice(0, titles);
}
