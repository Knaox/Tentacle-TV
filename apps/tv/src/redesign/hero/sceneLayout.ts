import { useMemo } from "react";
import { HERO_STRIP_VISIBLE, heroStripTileWidth, OPEN_PAGE, type CardSize } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import { useCardMetrics } from "../cards/cardSizeMode";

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

/** Ce qu'une vignette de la bande a de fixe ; sa taille suit le réglage (`stripTileOf`). */
export const STRIP = { gap: 24, radius: 16, barInset: 14, labelGap: 20, labelHeight: 34 } as const;

export interface StripTile {
  /** Ce qui tient à l'écran. */
  visible: number;
  width: number;
  height: number;
  /** D'une vignette à la suivante. */
  step: number;
}

/** Une vignette de la bande à la taille réglée : la largeur du contenu en parts égales. Normale : 312 × 176, celle de l'artefact. */
export function stripTileOf(size: CardSize): StripTile {
  const visible = HERO_STRIP_VISIBLE[size];
  const width = heroStripTileWidth(SCENE.width - SCENE.left - TV_STAGE.safe.x, STRIP.gap, visible);
  return { visible, width, height: Math.ceil((width * 9) / 16), step: width + STRIP.gap };
}

export function useStripTile(): StripTile {
  const { size } = useCardMetrics();
  return useMemo(() => stripTileOf(size), [size]);
}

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
