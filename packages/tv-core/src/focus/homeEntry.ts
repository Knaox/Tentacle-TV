/**
 * L'entrée des pages à HÉROS et à RANGÉES — l'accueil et « Pour vous » : la
 * clé que le focus vise à l'arrivée (`screenEntry.ts` la tient), selon l'état
 * de la page.
 *
 * Les clés sont celles que les vues donnent à leurs éléments (en-têtes de
 * `HomeView`, `ForYouView`, `StatusPanel`, `MediaRow`) : le bouton principal
 * du panneau d'état, la première vignette de la scène, la première carte d'une rangée.
 *
 * Module pur.
 */

/** Le bouton principal du panneau d'état (Réessayer…). */
export const STATUS_PRIMARY_KEY = "status:primary";
/**
 * L'ANCRE d'une page qui n'a rien à viser : un chargement, un vide sans bouton,
 * une étape qui attend. Un point invisible, que la page remplace dès sa première
 * vraie cible. Sans aucune cible, un téléviseur n'a plus de focus : les flèches
 * ne mènent nulle part, et sur Apple TV le Retour n'arrive plus à l'app, qui se
 * FERME (relevé sur un serveur lent, 2026-12-30). Une page sans cible rend donc
 * cette clé pour entrée, jamais « rien ».
 */
export const STATUS_ANCHOR_KEY = "status:anchor";
/** La première vignette de la bande de la scène (`hero/heroStrip.ts`) : la première reprise. */
export const HERO_PRIMARY_KEY = "hero:primary";
/**
 * Pendant le chargement de l'accueil, le focus se tient DANS le contenu, sur
 * une ancre invisible (`HomeView`) : sans elle, tvOS le posait sur la
 * navigation — seule cible de l'écran —, qui se dépliait, puis se repliait à
 * l'arrivée du héros (retour d'essai, 2026-10-04).
 */
export const HOME_LOADING_KEY = "home:loading";

/** La clé d'une carte de rangée : `<rangée>:<index>` (`MediaRow`). */
export function rowCardKey(rowKey: string, index: number): string {
  return `${rowKey}:${index}`;
}

export interface HomeReadiness {
  /** Les vedettes ET les bibliothèques sont en échec : le panneau d'erreur. */
  failed: boolean;
  /** Chaque source a répondu (données ou échec) : les vedettes, la reprise — les deux sources du héros —, les bibliothèques. */
  featuredSettled: boolean;
  resumeSettled: boolean;
  librariesSettled: boolean;
  /** Le premier héros attend l'art de son titre (logo, fond). */
  heroPending: boolean;
  /** Le premier héros attend son IMAGE — au plus `HERO_IMAGE_WAIT_MS`. */
  heroImagePending: boolean;
}

/**
 * Ce que l'accueil attend au plus l'image de son premier héros : au-delà, il
 * se montre sans elle — un réseau lent ne le retient pas.
 */
export const HERO_IMAGE_WAIT_MS = 1500;

/**
 * L'accueil se montre D'UN BLOC, en haut, sur son héros : il charge tant
 * que les sources du héros (vedettes, reprise) et les bibliothèques n'ont pas
 * répondu, ou que le premier héros attend son art, puis son image (bornée :
 * `HERO_IMAGE_WAIT_MS`) — sans elle, le cadre du héros paraissait vide, et
 * l'image tombait après les rangées (retour d'essai, Apple TV, 2026-10-05).
 * Avant, il se montrait dès la première réponse : le focus se posait sur une
 * rangée, puis le héros s'insérait au-dessus et la page remontait. Les
 * rangées qui arrivent ensuite se rangent sous le héros, sans rien déplacer
 * de ce qu'on regarde.
 */
export function homeLoading(state: HomeReadiness): boolean {
  if (state.failed) return false;
  return !state.featuredSettled || !state.resumeSettled || !state.librariesSettled || state.heroPending || state.heroImagePending;
}

export interface HomeEntryState {
  /** Les vedettes ET les bibliothèques sont en échec : le panneau d'erreur. */
  failed: boolean;
  /** Le premier chargement, ou le premier héros qui attend son art. */
  loading: boolean;
  /** Rien à montrer. */
  empty: boolean;
  /** Un héros est affiché. */
  hasHero: boolean;
  /** La première rangée affichée, ou `null`. */
  firstRowKey: string | null;
}

/**
 * L'accueil : l'erreur → « Réessayer » ; le chargement → l'ancre invisible
 * (`HOME_LOADING_KEY`) ; l'accueil vide, sans bouton → l'ancre de son panneau ;
 * une scène → la première vignette de sa bande ; sinon la première carte.
 */
export function homeEntryKey(state: HomeEntryState): string | null {
  if (state.failed) return STATUS_PRIMARY_KEY;
  if (state.loading) return HOME_LOADING_KEY;
  if (state.empty) return STATUS_ANCHOR_KEY;
  if (state.hasHero) return HERO_PRIMARY_KEY;
  return state.firstRowKey ? rowCardKey(state.firstRowKey, 0) : null;
}

export interface ForYouEntryState {
  /** Un panneau d'état remplace la page ; `withAction` : il a un bouton principal. */
  status: { withAction: boolean } | null;
  hasHero: boolean;
  /** La première étagère, ou `null`. */
  firstShelfKey: string | null;
}

/**
 * « Pour vous » : un panneau d'état → son bouton s'il en a un, sinon son
 * ancre ; une scène → la première vignette de sa bande ; sinon la première carte.
 */
export function forYouEntryKey(state: ForYouEntryState): string | null {
  if (state.status) return state.status.withAction ? STATUS_PRIMARY_KEY : STATUS_ANCHOR_KEY;
  if (state.hasHero) return HERO_PRIMARY_KEY;
  return state.firstShelfKey ? rowCardKey(state.firstShelfKey, 0) : null;
}
