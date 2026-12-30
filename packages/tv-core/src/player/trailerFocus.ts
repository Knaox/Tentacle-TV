import type { Direction } from "../remote/intents";
import { panelReturnTarget } from "./playerFocus";
import { TRAILER_BACK_KEY, TRAILER_CLOSE_KEY, type TrailerState } from "./trailerChrome";
import type { TrailerPanel, TrailerTools } from "./trailerPanels";

/**
 * Le FOCUS de la bande-annonce (lecteur simplifié), en règles pures. La même
 * disposition que le grand lecteur : la barre, et sous elle UNE rangée.
 *
 * ```
 *  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━   ← trailer:timeline (la barre)
 *  (❚❚) [Sous-titres] [Qualité]        [Voir la fiche]
 *    trailer:playpause, :subtitles, :quality   trailer:close
 * ```
 *
 * - Le PREMIER focus : la sortie pendant le chargement, ou quand rien d'autre
 *   n'est à cibler (« indisponible ») — « Retour », sous le titre, un AUTRE
 *   bouton que « Voir la fiche », donc une autre clé (`trailer:back`) : sous la
 *   même, l'attente comptait pour une visite de la rangée, et le premier BAS
 *   depuis la barre menait à la sortie ; en lecture, Lecture/Pause ; la barre quand le chrome est estompé. La
 *   lecture qui commence RÉCLAME cette entrée (`trailerStartClaim`) : la
 *   sortie du chargement garderait sinon un focus valable. Sur la barre, ←/→
 *   avancent et reculent (`trailerControls.ts`), OK met en pause.
 * - Chrome estompé, seule la barre reste focalisable — le focus y revient
 *   (`trailerFocusClaim`) : à la réapparition, le premier OK montre, le
 *   second met en pause (la règle « OK puis OK » du grand lecteur, la même
 *   sur les deux plateformes, `osdReveal.ts`).
 * - Sous-titres et qualité n'existent que si `trailerTools` les rend (capacité
 *   `trailers.player`, quelque chose à choisir).
 * - Un panneau ouvert retient le focus (feuille) ; refermé, il le rend au
 *   bouton qui l'a ouvert.
 *
 * La plateforme pose les préférences, les voisins (`trailerNeighbor`) et
 * l'infocalisable ; elle RÉCLAME l'entrée à chaque changement de
 * `trailerEntryKey`.
 */

export const TRAILER_TIMELINE_KEY = "trailer:timeline";
export const TRAILER_PLAYPAUSE_KEY = "trailer:playpause";
export const TRAILER_SUBTITLES_KEY = "trailer:subtitles";
export const TRAILER_QUALITY_KEY = "trailer:quality";

export type TrailerTargetKey =
  | typeof TRAILER_BACK_KEY
  | typeof TRAILER_CLOSE_KEY
  | typeof TRAILER_PLAYPAUSE_KEY
  | typeof TRAILER_SUBTITLES_KEY
  | typeof TRAILER_QUALITY_KEY
  | typeof TRAILER_TIMELINE_KEY;

/** Ce que les règles du focus regardent de l'écran. */
export interface TrailerFocusView {
  state: TrailerState;
  tools: TrailerTools;
  /** Le chrome est à l'écran (`trailerChromeShown`). */
  chromeShown: boolean;
  /** Le panneau ouvert, s'il y en a un. */
  panel: TrailerPanel | null;
}

/** Le bouton qui ouvre chaque panneau — celui à qui le focus revient. */
export const TRAILER_PANEL_OPENERS: Readonly<Record<TrailerPanel, TrailerTargetKey>> = {
  subtitles: TRAILER_SUBTITLES_KEY,
  quality: TRAILER_QUALITY_KEY,
};

/** La rangée sous la barre, de gauche à droite : Lecture/Pause, les boutons présents, « Voir la fiche ». */
export function trailerRowKeys(tools: TrailerTools): TrailerTargetKey[] {
  const keys: TrailerTargetKey[] = [TRAILER_PLAYPAUSE_KEY];
  if (tools.subtitles) keys.push(TRAILER_SUBTITLES_KEY);
  if (tools.quality) keys.push(TRAILER_QUALITY_KEY);
  keys.push(TRAILER_CLOSE_KEY);
  return keys;
}

/** Les boutons qui peuvent composer la rangée ; « Retour », pendant l'attente, n'en est pas. */
const ROW_KEYS: ReadonlySet<string> = new Set(trailerRowKeys({ subtitles: true, quality: true }));

/** Le bouton que BAS retrouvera sous la barre : le dernier visité de la rangée (la règle du grand lecteur, `rememberRowKey`). */
export function rememberTrailerButton(previous: string | null, focusedKey: string): string | null {
  return ROW_KEYS.has(focusedKey) ? focusedKey : previous;
}

/** Les cibles montées, dans l'ordre de lecture : la barre, puis sa rangée. */
export function trailerTargets(view: Pick<TrailerFocusView, "state" | "tools">): TrailerTargetKey[] {
  if (view.state !== "playing") return [TRAILER_BACK_KEY];
  return [TRAILER_TIMELINE_KEY, ...trailerRowKeys(view.tools)];
}

/**
 * L'entrée : hors lecture, la sortie (rien d'autre à cibler) ; en lecture,
 * Lecture/Pause ; la barre quand le chrome est estompé.
 */
export function trailerEntryKey(view: Pick<TrailerFocusView, "state" | "tools" | "chromeShown">): TrailerTargetKey {
  if (view.state !== "playing") return TRAILER_BACK_KEY;
  return view.chromeShown ? TRAILER_PLAYPAUSE_KEY : TRAILER_TIMELINE_KEY;
}

/**
 * La lecture COMMENCE (l'état précédent n'était pas la lecture) : l'entrée se
 * réclame, même si la sortie du chargement garde un focus valable. Sinon,
 * `null`. Panneau ouvert : la feuille a la main.
 */
export function trailerStartClaim(previous: TrailerState | null, view: TrailerFocusView): TrailerTargetKey | null {
  if (previous === "playing" || view.state !== "playing" || view.panel !== null) return null;
  return trailerEntryKey(view);
}

/**
 * Une cible peut-elle prendre le focus ? Montée, aucun panneau ouvert, et —
 * chrome estompé pendant la lecture — la barre seule (ce qu'on ne voit pas
 * ne se focalise pas).
 */
export function trailerFocusable(key: string, view: TrailerFocusView): boolean {
  if (view.panel !== null) return false;
  if (!(trailerTargets(view) as string[]).includes(key)) return false;
  if (view.state === "playing" && !view.chromeShown) return key === TRAILER_TIMELINE_KEY;
  return true;
}

/**
 * La cible à RÉCLAMER, ou `null` : le focus est hors des cibles focalisables
 * (bouton disparu, chrome estompé sur la rangée, rien encore) → l'entrée.
 * Panneau ouvert : la feuille a la main.
 */
export function trailerFocusClaim(view: TrailerFocusView, focusedKey: string | null): TrailerTargetKey | null {
  if (view.panel !== null) return null;
  if (focusedKey !== null && trailerFocusable(focusedKey, view)) return null;
  return trailerEntryKey(view);
}

/** Où va le focus quand un panneau se referme : son bouton, si le chrome est là. */
export function trailerPanelReturnKey(panel: TrailerPanel, chromeShown: boolean): string | null {
  return panelReturnTarget(TRAILER_PANEL_OPENERS[panel], chromeShown);
}

/** Un voisin : une cible, ou rester (le focus ne bouge pas — la barre garde ←/→ pour la vidéo). */
export type TrailerNeighbor = TrailerTargetKey | "stay";

/**
 * Le voisin d'une cible dans une direction. La barre court d'un bord à
 * l'autre : BAS depuis elle retrouve le dernier bouton visité de sa rangée
 * (`lastButton`), sinon Lecture/Pause ; HAUT depuis un bouton la rejoint. Une
 * cible infocalisable (chrome estompé, panneau) n'est jamais un voisin : on
 * reste.
 */
export function trailerNeighbor(
  key: string,
  direction: Direction,
  view: TrailerFocusView,
  lastButton: string | null = null,
): TrailerNeighbor {
  if (view.state !== "playing") return "stay";
  const row = trailerRowKeys(view.tools);
  const pick = (target: TrailerTargetKey | undefined): TrailerNeighbor =>
    target !== undefined && trailerFocusable(target, view) ? target : "stay";
  if (key === TRAILER_TIMELINE_KEY) {
    return direction === "bas" ? pick(row.find((k) => k === lastButton) ?? row[0]) : "stay";
  }
  const index = row.indexOf(key as TrailerTargetKey);
  if (index < 0) return "stay";
  if (direction === "haut") return pick(TRAILER_TIMELINE_KEY);
  if (direction === "bas") return "stay";
  return pick(row[index + (direction === "droite" ? 1 : -1)]);
}
