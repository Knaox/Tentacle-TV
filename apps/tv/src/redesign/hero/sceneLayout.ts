import { OPEN_PAGE } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";

/**
 * La SCÈNE d'une page (Accueil, « Pour vous ») — les cotes de l'artefact « Mue
 * TV » (`.scene`, `.told`, `.stl`), sur 1920 × 1080 : l'image du titre plein
 * cadre sous un seul voile, son texte, et au bas la bande des vignettes qui la
 * commandent. Sa hauteur et l'écart d'avant la première rangée viennent de
 * tv-core (`OPEN_PAGE`), qui y pose les rangées.
 */
export const SCENE = {
  width: OPEN_PAGE.width,
  height: OPEN_PAGE.heroHeight,
  gap: OPEN_PAGE.heroGap,
  /** Ce que la page défile quand le focus descend à la première rangée. */
  travel: OPEN_PAGE.heroHeight + OPEN_PAGE.heroGap - OPEN_PAGE.anchorTop,
  left: TV_STAGE.contentLeft,
  /** L'image s'arrête un cheveu avant le bas : le voile y est plein. */
  imageHeight: OPEN_PAGE.heroHeight - 4,
  /** Le haut du contenu d'une page sans scène. */
  bareTop: 48,
  /** La colonne de texte, et la largeur du résumé (34 corps de 28). */
  textWidth: 1100,
  synopsisWidth: 952,
  /** L'écart entre le texte et la bande. */
  stripGap: 40,
} as const;

/** Une vignette de la bande : cinq tiennent dans la largeur du contenu. */
export const STRIP = { width: 312, height: 176, gap: 24, radius: 16, barInset: 14, labelGap: 20, labelHeight: 34 } as const;

/** La hauteur de la bande, légende comprise. */
export const STRIP_HEIGHT = STRIP.height + STRIP.labelGap + STRIP.labelHeight;

/**
 * Le corps du titre géant : le plus grand qui tienne sur UNE ligne de 1080, 200
 * au plus — le calcul même de l'artefact (`fit`, `js/kit.js`), pour que chaque
 * titre y ait exactement la même taille.
 */
export function sceneTitleSize(title: string): number {
  return Math.round(Math.min(200, 1080 / (title.length * 0.405 + 0.3)));
}

/** La dérive de l'image de la scène (artefact « Mue TV », `drv`) ; par plateforme : `sceneMotion`. */
export interface SceneDrift {
  ms: number;
  curve: readonly [number, number, number, number];
  /** D'où elle part : plus grande, et décalée d'une part de la largeur. */
  scale: number;
  shift: number;
}

/** L'arrivée du texte (`rise`) : chaque morceau monte de `dy`, `step` ms après le précédent. */
export interface SceneRise {
  dy: number;
  step: number;
}
