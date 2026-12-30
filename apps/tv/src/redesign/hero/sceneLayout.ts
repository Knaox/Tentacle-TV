import { OPEN_HERO_WATCH, OPEN_PAGE } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import type { StageRect } from "../cards/trailerPreviewPort";

/**
 * La SCÈNE d'une page (Accueil, « Pour vous ») — les cotes de l'artefact « Mue
 * TV » (`.scene`, `.stl`), sur 1920 × 1080 : l'image du titre plein cadre sous
 * un seul voile, son texte, et au bas de la scène la bande des vignettes qui
 * la commandent. Ce que la page en sait (hauteur, écart, place de la vidéo)
 * vient de tv-core (`OPEN_PAGE`, `OPEN_HERO_WATCH`).
 */
export const SCENE = {
  width: OPEN_PAGE.width,
  /** L'image et tout ce que la scène écrit. */
  height: OPEN_PAGE.heroHeight,
  gap: OPEN_PAGE.heroGap,
  left: TV_STAGE.contentLeft,
  /** Le haut de la cible (et du contenu d'une page sans scène) : la cible va de là au bas de la scène, jamais sous le rail. */
  targetTop: 48,
  targetWidth: OPEN_PAGE.width - TV_STAGE.contentLeft - OPEN_PAGE.safeRight,
  /** La colonne de texte, et la largeur du résumé. */
  textWidth: 1100,
  synopsisWidth: 952,
  /** L'écart entre le texte et la bande ; sans bande, entre le texte et le bas de la scène. */
  stripGap: 40,
  bottomGap: 56,
} as const;

/** Le logo du titre, au plus grand. */
export const SCENE_LOGO = { width: 760, height: 230 } as const;

/** La hauteur de la cible (`HeroBanner`). */
export const SCENE_TARGET_HEIGHT = SCENE.height - SCENE.targetTop;

/** Une vignette de la bande : cinq tiennent dans la largeur du contenu. */
export const STRIP = { width: 312, height: 176, gap: 24, radius: 16, barInset: 14, labelGap: 20, labelHeight: 34 } as const;

/** Le rectangle de la scène pour le lecteur unique de la page (`PreviewStage`) : plein
 *  cadre, comme son image — tv-core `openStageRects` le cale au retrait du contenu. */
export const SCENE_STAGE_RECT: StageRect = {
  x: 0,
  y: OPEN_PAGE.heroTop,
  width: OPEN_PAGE.width,
  height: OPEN_PAGE.heroHeight,
  radius: OPEN_PAGE.heroRadius,
  mediaWidth: OPEN_HERO_WATCH.mediaWidth,
};

/** La dérive de l'image de la scène (artefact « Mue TV », `drv`) ; par plateforme : `sceneMotion`. */
export interface SceneDrift {
  ms: number;
  curve: readonly [number, number, number, number];
}
