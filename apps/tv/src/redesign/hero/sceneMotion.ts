/** La dérive de l'image de la scène (artefact « Mue TV », `drv`). */
export interface SceneDrift {
  ms: number;
  curve: readonly [number, number, number, number];
}

/** Android TV : l'image est posée, rien ne bouge. L'Apple TV : `sceneMotion.ios.ts`. */
export const SCENE_DRIFT: SceneDrift | null = null;

/** Le texte d'un titre qui arrive : en fondu seul. */
export const SCENE_TEXT_RISE: number = 0;
