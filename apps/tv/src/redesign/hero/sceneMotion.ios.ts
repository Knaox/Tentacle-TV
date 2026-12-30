import type { SceneDrift, SceneRise } from "./sceneLayout";

/** Apple TV : l'image recule lentement, puis se pose. Une fois par titre. */
export const SCENE_DRIFT: SceneDrift | null = { ms: 14_000, curve: [0.16, 0.6, 0.3, 1], scale: 1.09, shift: 0.014 };

/** Le texte d'un titre qui arrive monte, morceau après morceau. */
export const SCENE_RISE: SceneRise | null = { dy: 22, step: 36 };

/** Quand la page descend aux rangées, l'image part moins vite que son texte (`track`, `js/focus.js`). */
export const SCENE_PARALLAX: number = 0.42;
