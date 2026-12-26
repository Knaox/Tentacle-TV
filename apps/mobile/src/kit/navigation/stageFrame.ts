/**
 * Mesurer une vue là où l'on dessine : depuis le coin de la pile, qui couvre tout le verre. `measureInWindow` seul ne
 * suffit pas : Android y retire la barre d'état (`RootViewUtil.getViewportOffset`), et une affiche partait et se rangeait
 * d'autant au-dessus de sa carte. La pile se mesure pareil : la différence est juste partout.
 */
import type { View } from "react-native";
import type { Rect } from "./zoomGeometry";

let ground: View | null = null;

/** Le `ref` de la pile racine, la seule qui ne bouge jamais. */
export const stageGround = (view: View) => {
  ground = view;
  return () => { if (ground === view) ground = null; };
};

function inWindow(view: View | null): Rect | null {
  let rect: Rect | null = null;
  // Fabric répond tout de suite, depuis l'arbre de mise en page : transformations et défilement compris.
  view?.measureInWindow((x, y, w, h) => { rect = { x, y, w, h }; });
  return rect;
}

export function measureOnStage(view: View | null): Rect | null {
  const rect = inWindow(view);
  const corner = inWindow(ground);
  return rect && corner ? { ...rect, x: rect.x - corner.x, y: rect.y - corner.y } : rect;
}
