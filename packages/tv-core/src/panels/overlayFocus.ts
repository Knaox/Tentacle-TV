/**
 * Le FOCUS des surimpressions qui couvrent un écran :
 *
 * - le VOILE HORS LIGNE (le serveur ne répond plus) : il entre par
 *   « Réessayer » ; le pavé n'en sort par aucun côté ; si un écran d'en
 *   dessous réclame le focus (son propre état d'erreur, né de la même panne),
 *   il revient sur la dernière cible du voile qui l'a tenu ; Menu n'y est
 *   JAMAIS pris — l'application quitte, la règle qu'App Review vérifie ;
 * - le MOTEUR qui n'a pas démarré : comme le voile hors ligne, sur « Réessayer » ;
 * - l'ERREUR D'UN ÉCRAN : elle entre par « Réessayer », jamais par « Retour »,
 *   posé à côté.
 *
 * Des clés et des décisions, partagées par la vue et le branchement.
 */

/** Le voile hors ligne : son groupe (le panneau), ses deux cibles, son entrée. */
export const OFFLINE_VEIL = {
  group: "offline:panel",
  retry: "offline:retry",
  unpair: "offline:unpair",
} as const;

export const OFFLINE_VEIL_KEYS: readonly string[] = [OFFLINE_VEIL.retry, OFFLINE_VEIL.unpair];

/** Ce que décide le voile : son entrée, un piège des quatre côtés, Menu jamais pris. */
export const OFFLINE_VEIL_FOCUS = {
  entry: OFFLINE_VEIL.retry,
  trapped: true,
  takesBack: false,
} as const;

/** Le moteur de l'app n'a pas démarré : la même tenue que le voile hors ligne, une seule cible. */
export const ENGINE_DOWN = {
  group: "engine:panel",
  retry: "engine:retry",
} as const;

/** L'erreur d'un écran : « Réessayer » en entrée, « Retour » à côté. */
export const SCREEN_ERROR_FOCUS = {
  entry: "screenError:retry",
  back: "screenError:back",
} as const;
