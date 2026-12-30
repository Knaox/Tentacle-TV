import { isNavKey } from "../nav/railKeys";
import { HOME_LOADING_KEY, STATUS_ANCHOR_KEY } from "./homeEntry";

/**
 * L'ENTRÉE d'un écran, et le RETOUR sur lui — où va le focus quand on arrive,
 * et quand la pile redescend sur l'écran.
 *
 * L'arrivée est un temps, pas un instant : l'entrée de l'écran change pendant
 * qu'il se charge (rien → le panneau d'état → le héros), et tvOS donnerait de
 * lui-même le focus à ce qui est en haut à gauche — la navigation, qui
 * s'ouvrirait le temps d'un éclair. Pendant l'ARRIVÉE, l'entrée du moment
 * porte donc la préférence de focus (posée avant le rendu de ses cibles) et
 * se réclame à chaque changement. L'arrivée se CLÔT :
 * - au premier focus de CONTENU — l'entrée a été atteinte, ou l'utilisateur
 *   est déjà ailleurs dans la page ;
 * - au premier focus dans la NAVIGATION plus de `ARRIVAL_RAIL_IS_USER_MS`
 *   après le premier rendu de l'écran : c'est l'utilisateur qui l'a gagnée —
 *   une affiche arrivée plus tard ne lui volera pas le focus.
 *
 * Au RETOUR (la pile redescend), le focus revient au dernier élément de
 * contenu qui l'avait, s'il est encore monté ; sinon à l'entrée — jamais au
 * premier passage, que l'arrivée tient déjà.
 *
 * La plateforme applique : la préférence (tvOS : `hasTVPreferredFocus`), la
 * réclamation, le moment du retour. Le délai se compte depuis le PREMIER rendu
 * de l'écran, pas depuis le dernier changement d'entrée (relevé tel quel).
 *
 * Module pur : l'horloge est passée par l'appelant.
 */

/** Un focus dans la navigation plus tard que ça après l'arrivée vient de l'utilisateur. */
export const ARRIVAL_RAIL_IS_USER_MS = 600;

export interface ScreenArrival {
  /** L'arrivée dure : l'entrée porte la préférence et se réclame. */
  readonly open: boolean;
  /** La clé qui porte la préférence en ce moment. */
  readonly preferred: string | null;
  /** Le premier rendu de l'écran (ms). */
  readonly startedAt: number;
}

/** Ce que la plateforme doit faire de la préférence : la retirer d'une clé, la poser sur une autre. */
export interface PreferenceChange {
  readonly unprefer: string | null;
  readonly prefer: string | null;
}

/** L'arrivée d'un écran qui se rend pour la première fois. */
export function startArrival(now: number): ScreenArrival {
  return { open: true, preferred: null, startedAt: now };
}

/**
 * Au rendu : pendant l'arrivée, la préférence suit l'entrée du moment (posée
 * AVANT que ses cibles se rendent). Hors de l'arrivée, rien.
 */
export function preferEntry(arrival: ScreenArrival, entryKey: string | null): { arrival: ScreenArrival; change: PreferenceChange | null } {
  if (!arrival.open || arrival.preferred === entryKey) return { arrival, change: null };
  return {
    arrival: { ...arrival, preferred: entryKey },
    change: { unprefer: arrival.preferred, prefer: entryKey },
  };
}

/** L'entrée vient de changer (ou l'écran se monte) : la clé à réclamer, pendant l'arrivée seulement. */
export function entryClaim(arrival: ScreenArrival, entryKey: string | null): string | null {
  return arrival.open && entryKey ? entryKey : null;
}

/**
 * Un focus posé dans l'écran clôt-il l'arrivée ? Oui pour du contenu ; pour la
 * navigation (`inRail`), seulement passé `ARRIVAL_RAIL_IS_USER_MS`.
 */
export function closesArrival(arrival: ScreenArrival, inRail: boolean, now: number): boolean {
  return arrival.open && (!inRail || now - arrival.startedAt > ARRIVAL_RAIL_IS_USER_MS);
}

/**
 * Un focus dans la NAVIGATION pendant l'arrivée, avant `ARRIVAL_RAIL_IS_USER_MS` :
 * c'est la plateforme qui l'y a posé, pas l'utilisateur — tvOS, au bout d'une
 * transition (« Qui regarde ? » → l'accueil, en fondu), donne le focus à ce
 * qui est en haut à gauche, et la préférence de l'entrée n'y peut rien. La
 * navigation ne s'ouvre pas pour lui, et l'entrée se réclame aussitôt : sans
 * quoi elle se dépliait puis se repliait au lancement (retour d'essai, Apple
 * TV, 2026-10-05).
 */
export function railHeldByArrival(arrival: ScreenArrival, now: number): boolean {
  return arrival.open && now - arrival.startedAt <= ARRIVAL_RAIL_IS_USER_MS;
}

/** Entre le départ d'un élément et le focus que la plateforme pose à sa place : une image ou deux, davantage sur un appareil chargé. */
export const FOCUS_LOSS_MS = 500;

/** Le dernier élément de l'écran à avoir tenu le focus. */
export interface FocusHolder {
  readonly key: string;
  /** Quand il l'a lâché (ms) ; `null` : il le tient — ou il est parti sans le dire (démonté, son évènement se perd). */
  readonly releasedAt: number | null;
}

/** Un focus posé ou lâché dans l'écran : qui le tient désormais. */
export function focusHolderAfter(holder: FocusHolder | null, key: string, focused: boolean, now: number): FocusHolder | null {
  if (focused) return { key, releasedAt: null };
  return holder?.key === key ? { key, releasedAt: now } : holder;
}

/** Une surface posée par-dessus l'écran (le voile hors ligne) s'en va avec le focus : l'écran n'a plus de tenant. */
export function focusHolderGone(now: number): FocusHolder {
  return { key: "", releasedAt: now };
}

/**
 * Un focus dans la NAVIGATION que personne n'a demandé : ce qui le tenait dans la page vient de DISPARAÎTRE (le
 * chargement qui rend la page, « Réessayer » qui laisse place au contenu, la carte qu'on retire, le voile hors ligne qui
 * s'en va), et la plateforme en a choisi un autre — tvOS, ce qui est le plus haut à l'écran, donc « Rechercher ».
 * L'arrivée se rouvre : la navigation reste fermée, l'entrée se réclame. Qui GAGNE la navigation laisse derrière lui un
 * élément encore là, et une entrée de la navigation qui s'en va (masquée) n'est pas la page : jamais repris.
 */
export function railTakenByLoss(holder: FocusHolder | null, isMounted: (key: string) => boolean, now: number): boolean {
  if (!holder || isNavKey(holder.key) || isMounted(holder.key)) return false;
  return holder.releasedAt === null || now - holder.releasedAt <= FOCUS_LOSS_MS;
}

/**
 * Une cible qui TIENT le focus en attendant — l'ancre invisible de l'accueil
 * (`HOME_LOADING_KEY`), celle d'une page sans rien à viser
 * (`STATUS_ANCHOR_KEY`) — n'est pas du contenu : elle ne clôt pas l'arrivée (l'entrée qui suit, le héros, se réclame encore) et ne se retient
 * pas comme dernier contenu (`lastContentAfter`).
 */
export function holdsArrival(focusKey: string): boolean {
  return focusKey === HOME_LOADING_KEY || focusKey === STATUS_ANCHOR_KEY;
}

/**
 * L'entrée d'une page à barre, qui en a TOUJOURS une : sans rien à viser (`null` :
 * elle se charge, elle est vide), son ancre. La barre repliée ne compte pas :
 * tvOS n'y pose aucun focus tant qu'on n'a pas pressé une flèche, et Retour, en
 * premier geste, fermait l'app (relevé sur une fiche, Ma liste, Favoris et une
 * personne, serveur lent, 2026-12-30).
 */
export function entryOrAnchor(entryKey: string | null): string {
  return entryKey ?? STATUS_ANCHOR_KEY;
}

/**
 * L'ancre reste-t-elle montée ? Tant que la page n'a rien d'autre à viser ; puis
 * tant qu'elle PORTE encore le focus : retirée avant que le contenu ne l'ait
 * pris, la plateforme l'aurait posé dans la barre le temps d'un éclair. Personne
 * dessus, elle part aussitôt : on ne doit jamais pouvoir y monter.
 */
export function keepsAnchor(state: { entryKey: string; mounted: boolean; focusedKey: string | null }): boolean {
  if (state.entryKey === STATUS_ANCHOR_KEY) return true;
  return state.mounted && state.focusedKey === STATUS_ANCHOR_KEY;
}

/**
 * Le contenu arrive pendant que l'ancre porte le focus : l'entrée à réclamer,
 * même si l'arrivée est close (la barre visitée, puis quittée). `null` : le focus
 * est ailleurs — dans la barre ouverte, il y reste.
 */
export function anchorHandsOver(entryKey: string, focusedKey: string | null): string | null {
  return focusedKey === STATUS_ANCHOR_KEY && entryKey !== STATUS_ANCHOR_KEY ? entryKey : null;
}

/** La clôture : la préférence à retirer ; la réclamation en cours s'annule. */
export function closeArrival(arrival: ScreenArrival): { arrival: ScreenArrival; unprefer: string | null } {
  if (!arrival.open) return { arrival, unprefer: null };
  return { arrival: { ...arrival, open: false, preferred: null }, unprefer: arrival.preferred };
}

/** La dernière clé de CONTENU : seul un focus hors de la navigation la change. */
export function lastContentAfter(lastContent: string | null, focusedKey: string, inRail: boolean): string | null {
  return inRail ? lastContent : focusedKey;
}

/** La clé de contenu à viser : la dernière focalisée si elle est montée, sinon l'entrée. */
export function contentKeyOf(lastContent: string | null, entryKey: string | null, isMounted: (key: string) => boolean): string | null {
  return lastContent && isMounted(lastContent) ? lastContent : entryKey;
}

/** La pile redescend sur l'écran : la clé à réclamer — rien au premier passage. */
export function returnClaim(firstPassage: boolean, contentKey: string | null): string | null {
  return firstPassage ? null : contentKey;
}
