import { RATING_ENTRY, SCALE_FOCUS_KEYS, SHEET_CLOSE_KEY, scaleFocusKey, sheetActionKey } from "./sheetKeys";

/**
 * L'ENTRÉE du volet d'une carte et la cible de ses deux guides — ce que le
 * branchement d'une plateforme applique, sans rien décider lui-même.
 *
 * - L'entrée : l'échelle de la note, sur la note posée, sinon sur 5/10
 *   (`RATING_ENTRY`) ; sans note à poser, le premier geste ; sans geste, la
 *   ligne « Fermer », qui n'existe que là : le focus a toujours où se poser.
 *   Tant que la note se résout (`pending`), on attend : dans une
 *   `Modal` présentée, plus rien ne déplace le focus — le panneau ne se
 *   présente qu'une fois son entrée décidée, et elle ne bouge plus ensuite
 *   (noter ne déplace pas le focus). Un filet le présente quand même, sur le
 *   premier geste.
 * - Les gestes sont des LIGNES, de haut en bas : HAUT et BAS vont de l'un à
 *   l'autre, GAUCHE et DROITE ne servent qu'à l'échelle.
 * - Les guides (un par groupe, sur toute la largeur du volet : un cran n'est
 *   pas à l'aplomb des lignes) :
 *   - l'échelle → le cran RETENU (la note posée, sinon 5), jamais celui qui se
 *     trouve sur le chemin ; sans mémoire ;
 *   - les gestes → le PREMIER, toujours : on descend de l'échelle dans une
 *     liste, on y entre par son début ; sans mémoire.
 */

/** La note telle que le panneau la connaît. */
export interface SheetRating {
  /** La note posée, sur 10 ; `null` : aucune. */
  current: number | null;
  /** La note, ou ce qu'elle vise (la liste des notes, la série d'un épisode), se résout encore. */
  pending?: boolean;
}

/** Ce que le panneau sait de la note d'une carte. */
export interface SheetRatingFacts {
  /** La cible de la note est connue (l'identité TMDB du titre, ou de sa série). */
  target: boolean;
  /** Elle se résout encore (la série d'un épisode). */
  resolving: boolean;
  /** La fiche complète d'une carte de la bibliothèque est en route : on ne SAIT pas encore. */
  itemLoading: boolean;
  /** La note posée sur 10, `null` : aucune ; `undefined` : la liste des notes n'est pas là. */
  score: number | null | undefined;
}

/**
 * La note du panneau, ou `null` : rien à noter. « Pas encore su » (la fiche
 * complète en route, la cible en résolution) n'est pas « non notable » : la
 * note reste EN ATTENTE, et le panneau n'entre pas avant de savoir — décidée
 * trop tôt, l'entrée tombait sur « Lire » (mesuré en réel).
 */
export function sheetRatingOf(facts: SheetRatingFacts): Required<SheetRating> | null {
  const rateable = facts.target || facts.resolving || facts.itemLoading;
  if (!rateable) return null;
  return { current: facts.score ?? null, pending: !facts.target || facts.score === undefined };
}

/** Un geste, réduit à ce que les règles du focus en lisent. */
export interface SheetGesture {
  kind: string;
}

/** Le filet du grand panneau des cartes : une note qui tarde à se savoir ne le retient pas plus longtemps. */
export const SHEET_ENTRY_WAIT_MS = 1200;

/** Le filet du panneau d'un titre absent : son état se lit le plus souvent déjà sur sa carte. */
export const ABSENT_SHEET_ENTRY_WAIT_MS = 900;

/** Le premier geste, sinon « Fermer ». */
export function firstGestureOf(actions: readonly SheetGesture[]): string {
  return actions[0] ? sheetActionKey(actions[0].kind) : SHEET_CLOSE_KEY;
}

/** L'entrée, une fois la note connue ; `null` tant qu'elle se résout. */
export function sheetEntryOf(rating: SheetRating | null | undefined, actions: readonly SheetGesture[]): string | null {
  if (rating?.pending) return null;
  if (rating) return scaleFocusKey(rating.current ?? RATING_ENTRY);
  return firstGestureOf(actions);
}

/** L'entrée du moment : la note sue, ou le filet écoulé (le premier geste). À figer par
 *  l'appelant dès qu'elle n'est plus `null`. */
export function sheetEntryNow(rating: SheetRating | null | undefined, actions: readonly SheetGesture[], waited: boolean): string | null {
  return sheetEntryOf(rating, actions) ?? (waited ? firstGestureOf(actions) : null);
}

/** Le panneau d'un titre absent : présenté une fois l'état du titre su (le plus souvent déjà
 *  là : la carte l'a lu pour son badge), ou au filet. Sans note, il entre par « Demander »,
 *  sinon par « Fermer ». */
export function absentSheetEntry(actions: readonly SheetGesture[], known: boolean, waited: boolean): string | null {
  return known || waited ? sheetEntryOf(null, actions) : null;
}

/** Toutes les cibles du panneau — infocalisables, sauf l'entrée, jusqu'au premier focus (`choiceEntry`). */
export function sheetLockKeys(actions: readonly SheetGesture[]): string[] {
  return [...SCALE_FOCUS_KEYS, ...actions.map((action) => sheetActionKey(action.kind)), SHEET_CLOSE_KEY];
}

/** La ligne « Fermer » est dans le volet quand on y entre par elle : ni note ni geste où se poser. */
export function sheetNeedsClose(entry: string | null): boolean {
  return entry === SHEET_CLOSE_KEY;
}

/** Le guide de l'échelle vise le cran retenu : la note posée (relue au geste), sinon 5. */
export function sheetScaleTarget(rating: SheetRating | null | undefined): string {
  return scaleFocusKey(rating?.current ?? RATING_ENTRY);
}

/** Le guide des gestes vise le premier de la liste ; aucun geste : aucune cible. */
export function sheetActionsTarget(actions: readonly SheetGesture[]): string | null {
  return actions[0] ? sheetActionKey(actions[0].kind) : null;
}

/** Aucun des deux guides ne se souvient : l'échelle rend le cran retenu, les gestes le premier. */
export const SHEET_GUIDE_MEMORY = { scale: false, actions: false } as const;
