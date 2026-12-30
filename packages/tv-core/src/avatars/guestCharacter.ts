import { AVATAR_CHARACTERS } from "@tentacle-tv/shared";

/**
 * LE PERSONNAGE PROPOSÉ à un nouvel invité : tiré au sort dans la troupe, et
 * que personne ne porte déjà dans la famille. À la création, il devient sa
 * photo, comme s'il venait de la galerie.
 *
 * Rien ne dit quel personnage un profil porte : Jellyfin ne rend qu'une
 * étiquette d'image. Mais la galerie envoie l'image TELLE QUELLE, et Jellyfin
 * la rend de même (`WORN_PHOTO_QUERY`) : son POIDS, en octets, la reconnaît — les
 * trente-six en ont chacun un. Un poids inconnu (serveur muet, photo absente)
 * n'exclut rien : au pire, deux profils se ressemblent.
 *
 * Module pur : le hasard et les poids arrivent en arguments.
 */

/**
 * Ce qu'on demande à Jellyfin pour peser une photo. En WebP, un personnage (512
 * points) revient à l'octet près, là où il serait réencodé dix fois plus lourd
 * en PNG ; une vraie photo, elle, revient réduite (mesuré, Jellyfin 10.11).
 */
export const WORN_PHOTO_QUERY = "maxWidth=1080&quality=90&format=Webp";

/** La troupe battue comme un jeu de cartes (`random` : de 0 à 1 exclu). */
export function shuffledTroupe(random: () => number, ids: readonly string[] = AVATAR_CHARACTERS.map((character) => character.id)): string[] {
  const deck = [...ids];
  for (let last = deck.length - 1; last > 0; last--) {
    const pick = Math.min(last, Math.floor(random() * (last + 1)));
    [deck[last], deck[pick]] = [deck[pick], deck[last]];
  }
  return deck;
}

/**
 * Le premier de la pioche que la famille ne porte pas. Il se pèse un à un : sans
 * photo dans la famille, aucun ; d'ordinaire, un seul. Tous portés : le premier.
 */
export async function drawGuestCharacter(deck: readonly string[], worn: ReadonlySet<number>, weigh: (id: string) => Promise<number | null>): Promise<string | null> {
  if (worn.size === 0) return deck[0] ?? null;
  for (const id of deck) {
    const weight = await weigh(id);
    if (weight === null || !worn.has(weight)) return id;
  }
  return deck[0] ?? null;
}
