/**
 * Le focus du JUMELAGE d'un téléviseur — un automate d'étapes (code du relais,
 * serveur saisi, identifiants, code du serveur, succès), sans navigation
 * latérale : il n'y a pas encore de compte. Aucune étape n'a de croix : Retour
 * recule (`nav/screenBack.ts`). Module pur : la plateforme pose le focus, réclame.
 */

/** « Nouveau code », au bout du code affiché : l'entrée des écrans du code, dans tous ses états. */
export const PAIRING_NEW_CODE_KEY = "pairing:regenerate";
/** Le bandeau du code, et les autres chemins (mot de passe, langue) : deux sections, l'une sous l'autre. */
export const PAIRING_CODE_SECTION = "pairing:code";
export const PAIRING_WAYS_SECTION = "pairing:ways";
export const PAIRING_MANUAL_KEY = "pairing:manual";
/** L'autre langue : une seule pastille, dont la clé ne change pas quand on l'appuie. */
export const PAIRING_LANGUAGE_KEY = "pairing:language";

export const PAIRING_URL_KEY = "pairing:url";
export const PAIRING_CHECK_KEY = "pairing:check";

/** Les deux boutons des identifiants : BAS depuis le mot de passe entre par « Se connecter ». */
export const PAIRING_ACTIONS_GROUP = "pairing:actions";
export const PAIRING_USERNAME_KEY = "pairing:username";
export const PAIRING_PASSWORD_KEY = "pairing:password";
export const PAIRING_SIGN_IN_KEY = "pairing:signIn";
export const PAIRING_USE_CODE_KEY = "pairing:useCode";

/** « Continuer », sur « Bonsoir … ». */
export const PAIRING_CONTINUE_KEY = "pairing:continue";

/** Une étape, vue d'ici : son genre, ce qu'elle a déjà de rempli EN ARRIVANT, un refus de connexion. */
export interface PairingEntryInput {
  kind: "relayCode" | "serverCode" | "manualServer" | "manualLogin" | "success";
  /** Les champs étaient déjà remplis à l'arrivée sur l'étape : l'entrée est le bouton qui les envoie. */
  filled?: boolean;
  error?: unknown;
}

/**
 * L'entrée d'une étape (JU-1), réclamée à chaque changement d'étape ou de refus.
 * Les écrans du code entrent par « Nouveau code », qui reste monté pendant le
 * chargement, l'échec et l'expiration : le focus n'y bouge jamais. Un formulaire
 * entre par son premier champ, ou par son bouton s'il arrive rempli ; un refus
 * vide le mot de passe et lui rend le focus. Le succès attend « Continuer ».
 */
export function pairingEntryKey(step: PairingEntryInput): string {
  switch (step.kind) {
    case "relayCode":
    case "serverCode":
      return PAIRING_NEW_CODE_KEY;
    case "manualServer":
      return step.filled ? PAIRING_CHECK_KEY : PAIRING_URL_KEY;
    case "manualLogin":
      if (step.error) return PAIRING_PASSWORD_KEY;
      return step.filled ? PAIRING_SIGN_IN_KEY : PAIRING_USERNAME_KEY;
    case "success":
      return PAIRING_CONTINUE_KEY;
  }
}

/** Ces cibles paraissent sous l'OK qui a ouvert leur étape : seul un OK commencé sur elles y vaut. */
export const PAIRING_GUARDED_KEYS: readonly string[] = [
  PAIRING_NEW_CODE_KEY,
  PAIRING_MANUAL_KEY,
  PAIRING_URL_KEY,
  PAIRING_CHECK_KEY,
  PAIRING_SIGN_IN_KEY,
  PAIRING_CONTINUE_KEY,
];

/** Le temps où la plateforme peut encore rendre le focus au champ dont le clavier se retire. */
export const LOGIN_ERROR_RESTORE_MS = 1200;

/**
 * Après un refus de connexion (JU-4) : si l'IDENTIFIANT reprend le focus dans
 * `LOGIN_ERROR_RESTORE_MS` — la plateforme le rend au champ qui avait ouvert
 * le clavier —, le mot de passe est réclamé, une fois. `null` : rien.
 */
export function loginErrorReclaim(focusedKey: string): string | null {
  return focusedKey === PAIRING_USERNAME_KEY ? PAIRING_PASSWORD_KEY : null;
}
