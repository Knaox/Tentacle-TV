import type { SceneDrift } from "./sceneDrift";

/** Apple TV : l'image recule lentement, puis se pose — une fois par page (`drv`, `css/tv.css`). */
export const SCENE_DRIFT: SceneDrift | null = { ms: 14_000, curve: [0.16, 0.6, 0.3, 1], scale: 1.09, shift: 0.014 };

/** Quand la page descend, l'image part moins vite que son texte (`scroll`, `js/focus.js`). */
export const SCENE_PARALLAX: number = 0.42;
