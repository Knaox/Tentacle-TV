import { OPEN_PAGE } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import type { StageRect } from "../cards/trailerPreviewPort";

/**
 * La SCÈNE d'une page (Accueil, « Pour vous ») — les cotes de l'artefact « Mue
 * TV » (`.scene`, `.stl`), sur 1920 × 1080 : l'image du titre plein cadre sous
 * un seul voile, son texte, et au bas de la scène la bande des vignettes qui
 * la commandent.
 */
export const SCENE = {
  width: OPEN_PAGE.width,
  /** L'image et tout ce que la scène écrit. */
  height: 930,
  /** L'écart avant la première rangée : son titre se lit entier sous la scène. */
  gap: 30,
  left: TV_STAGE.contentLeft,
  /** La cible de la bannière : le cadre d'avant, jusqu'au bas de la scène — jamais sous le rail. */
  targetTop: OPEN_PAGE.heroTop,
  targetWidth: OPEN_PAGE.width - TV_STAGE.contentLeft - OPEN_PAGE.safeRight,
  /** La colonne de texte, et la largeur du résumé. */
  textWidth: 1100,
  synopsisWidth: 952,
  /** L'écart entre le texte et la bande ; sans bande, entre le texte et le bas de la scène. */
  stripGap: 40,
  bottomGap: 56,
} as const;

/** La hauteur de la cible (`HeroBanner`). */
export const SCENE_TARGET_HEIGHT = SCENE.height - SCENE.targetTop;

/** Une vignette de la bande : cinq tiennent dans la largeur du contenu. */
export const STRIP = { width: 310, height: 175, gap: 24, radius: 16, barInset: 14, labelGap: 20, labelHeight: 34 } as const;

/** La vidéo de la scène : ENTIÈRE, en 16:9 sur la hauteur de la scène, calée à droite. */
const MEDIA_WIDTH = Math.round((SCENE.height * 16) / 9);

/** Le rectangle de la scène pour le lecteur unique de la page (`PreviewStage`). */
export const SCENE_STAGE_RECT: StageRect = { x: 0, y: 0, width: SCENE.width, height: SCENE.height, radius: 0, mediaWidth: MEDIA_WIDTH };

/** La dérive de l'image de la scène (artefact « Mue TV », `drv`) ; par plateforme : `sceneMotion`. */
export interface SceneDrift {
  ms: number;
  curve: readonly [number, number, number, number];
}
