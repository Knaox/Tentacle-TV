/**
 * LA LANGUE AU DÉMARRAGE : le serveur garde celle du compte, l'appareil la
 * dernière connue. On demande au serveur, mais l'app n'attend jamais sa réponse
 * pour paraître : au-delà d'un instant, elle part avec la langue de l'appareil.
 *
 * Le 30/12/2026, un serveur qui acceptait sans répondre tenait l'app hors de
 * l'écran sans fin ; l'ouverture, elle, renonce au bout de huit secondes : elle
 * se retirait sur une page vide, sans texte ni focus.
 *
 * Module pur : la question et la minuterie sont chez l'appelant.
 */

/** Ce que le démarrage accorde à la réponse : l'ouverture dure plus longtemps, un serveur vif répond bien avant. */
export const BOOT_LANGUAGE_WAIT_MS = 1_500;

export interface BootLanguageAnswer {
  /** Ce que le serveur répond (`null` : rien de réglé). */
  answer: string | null;
  /** La langue de l'appareil quand la question est partie, et maintenant. */
  asked: string;
  current: string;
  /** Le jeton de la question, et celui d'aujourd'hui (`null` : plus de session). */
  askedToken: string;
  currentToken: string | null;
}

/**
 * La langue à poser quand la réponse arrive, ou `null` : rien à changer. Une
 * réponse tardive ne vaut que pour la session et la langue qui l'ont demandée :
 * entre-temps, on a pu changer de profil, ou de langue dans les réglages.
 */
export function bootLanguageToApply({ answer, asked, current, askedToken, currentToken }: BootLanguageAnswer): string | null {
  if (!answer || answer === current) return null;
  return currentToken === askedToken && current === asked ? answer : null;
}
