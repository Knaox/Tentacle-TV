import type { SceneDrift } from "./sceneLayout";

/** Apple TV : l'image recule lentement, puis se pose. Une fois par titre. */
export const SCENE_DRIFT: SceneDrift | null = { ms: 14_000, curve: [0.16, 0.6, 0.3, 1] };

/** Le texte d'un titre qui arrive monte d'autant, en points. */
export const SCENE_TEXT_RISE: number = 22;
