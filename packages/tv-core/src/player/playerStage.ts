/**
 * Ce que l'habillage du lecteur MONTRE, et qui tient le focus — des
 * dérivations pures de l'état du lecteur (Apple TV refondu). Les vues les
 * suivent (`PlayerChromeView`), le focus aussi : la même règle des deux
 * côtés, jamais deux copies.
 */

/** Ce que l'on sait d'une ouverture : le flux, sa première image, son erreur. */
export interface PlayerOpeningState {
  /** L'adresse du flux est connue. */
  hasStream: boolean;
  /** La première image est arrivée. */
  hasStarted: boolean;
  /** Une erreur de lecture est à dire. */
  hasError: boolean;
  /** L'ouverture a échoué : plus rien ne viendra. */
  failed: boolean;
}

/**
 * L'écran d'ouverture s'est RETIRÉ, l'habillage peut se montrer : la première
 * image est là, ou une erreur se dit par-dessus lui. Jamais sur une ouverture
 * ÉCHOUÉE : l'écran d'ouverture la dit, avec « Réessayer », et garde le focus.
 *
 * La vue et la restauration du focus lisent cette règle, la même : à l'échec,
 * l'erreur seule suffisait à la seconde, et le focus partait sur Lecture/Pause,
 * caché sous l'écran — rien de blanc, OK sans effet.
 */
export function playerOpened(s: PlayerOpeningState): boolean {
  return s.hasStream && (s.hasStarted || (s.hasError && !s.failed));
}

/** Ce que l'habillage lit de l'état du lecteur. */
export interface PlayerChromeState {
  /** La lecture a commencé (ni ouverture, ni échec avant la première image). */
  playing: boolean;
  /** L'habillage allumé par les contrôles (`overlayVisible`). */
  overlayVisible: boolean;
  /** Épinglé par la pause, tant que Retour ne l'a pas masqué. */
  pinned: boolean;
  scrubbing: boolean;
  /** Une surface « À suivre » (carte ou affiche de fin) est montée. */
  autoPlayActive: boolean;
  /** Un panneau (épisodes, pistes, réglages) est à l'écran. */
  panelShown: boolean;
  endScreenShown: boolean;
  /** Le message-outil, activé, couvre la dalle. */
  troubleCovers: boolean;
  skipShown: boolean;
  upNextShown: boolean;
  /** « Vous regardez encore ? » est à l'écran : il prend le coin, l'habillage se tait. */
  stillWatchingShown?: boolean;
}

export interface PlayerChromeVisibility {
  /** L'habillage à l'écran — avant ce qui le recouvre. */
  osdVisible: boolean;
  /** Ce qui recouvre fait taire le reste (pilule, carte). */
  covered: boolean;
  /** L'habillage À L'ÉCRAN : Retour le masque. */
  osdShown: boolean;
  pillShown: boolean;
  upNextShown: boolean;
}

/**
 * L'habillage : affiché, ou épinglé par la pause hors défilement ; il se tait
 * devant une carte « À suivre », et la vue devant le reste (panneau,
 * défilement, fin, message-outil activé).
 */
export function playerChromeVisibility(s: PlayerChromeState): PlayerChromeVisibility {
  const stillWatching = s.stillWatchingShown === true;
  const osdVisible = !stillWatching && ((s.overlayVisible && !s.autoPlayActive) || (s.pinned && !s.scrubbing));
  const covered = !s.playing || s.scrubbing || s.panelShown || s.endScreenShown || s.troubleCovers || stillWatching;
  return {
    osdVisible,
    covered,
    osdShown: s.playing && osdVisible && !s.panelShown && !s.scrubbing && !s.endScreenShown && !s.troubleCovers,
    pillShown: s.skipShown && !covered,
    upNextShown: s.upNextShown && !covered,
  };
}

/** Ce que le FOND du lecteur lit pour savoir s'il tient le focus. */
export interface PlayerBackgroundState {
  loading: boolean;
  overlayVisible: boolean;
  pinned: boolean;
  scrubbing: boolean;
  showSettings: boolean;
  showEpisodes: boolean;
  autoPlayActive: boolean;
  troubleCovers: boolean;
  /** Le genre de surimpression de l'arbitre (`skip`, `nextButton`, …). */
  overlayKind: string;
  /** « Vous regardez encore ? » tient la télécommande, comme un panneau. */
  stillWatchingShown?: boolean;
}

export interface PlayerBackgroundFocus {
  /** Quelque chose recouvre la vidéo : le fond se retire de l'accessibilité. */
  panelOpen: boolean;
  /** Focalisable : habillage caché, rien par-dessus, lecture commencée. */
  focusable: boolean;
  /** Il RÉCLAME le focus — sauf sous un bouton de saut, qui le garde. */
  claims: boolean;
}

/**
 * Le fond du lecteur : focalisable seulement quand l'habillage est caché et
 * que rien ne le recouvre — OK ou une direction le rallume. Jamais sous
 * l'écran d'ouverture : c'est sa sortie qui tient le focus.
 */
export function playerBackgroundFocus(s: PlayerBackgroundState): PlayerBackgroundFocus {
  const overlayShown = s.overlayVisible || (s.pinned && !s.scrubbing);
  const panelOpen = s.showSettings || s.autoPlayActive || s.showEpisodes || s.troubleCovers || s.stillWatchingShown === true;
  const focusable = !s.loading && !overlayShown && !panelOpen;
  const skipActive = s.overlayKind === "skip" || s.overlayKind === "nextButton";
  return { panelOpen, focusable, claims: focusable && !skipActive };
}
