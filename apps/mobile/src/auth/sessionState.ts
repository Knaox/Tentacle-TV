/**
 * La dernière session a-t-elle PRIS FIN (jeton refusé, confirmé par le serveur), plutôt qu'été quittée ?
 * L'écran de connexion le dit, au lieu d'un formulaire muet. En mémoire seulement : posé par le moteur
 * (`session/engineSession.ts`), effacé à la connexion suivante.
 */
let expired = false;

export function isSessionExpired(): boolean { return expired; }
export function setSessionExpired(value: boolean): void { expired = value; }
