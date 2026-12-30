export interface SceneDrift {
  ms: number;
  curve: readonly [number, number, number, number];
  /** Son agrandissement au départ, et son décalage en part de la largeur. */
  scale: number;
  shift: number;
}

/** Android TV : un glissement ou un fondu, jamais les deux. L'image est posée d'emblée. */
export const SCENE_DRIFT: SceneDrift | null = null;

/** L'image défile avec la page. */
export const SCENE_PARALLAX: number = 0;
