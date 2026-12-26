/**
 * Répondre à un défilement. Android annonce celui d'une liste PENDANT le dessin (`computeScroll`), et Reanimated
 * applique aussitôt ce qui attend : une valeur animée, mais aussi l'écran que React vient de retirer. Une vue disparaît
 * alors sous le pinceau, et l'app se ferme (`dispatchGetDisplayList`, `dispatchDraw`). La réponse attend donc l'image
 * suivante, avant le dessin. iOS n'est pas concerné, rien n'y change.
 *
 * À employer dans TOUT `useAnimatedScrollHandler` qui écrit une valeur partagée :
 * `onScroll: (event) => { const y = event.contentOffset.y; afterDraw(() => { scrollY.value = y; }); }`
 */
import { Platform } from "react-native";

const WAITS = Platform.OS === "android";

export function afterDraw(write: () => void): void {
  "worklet";
  if (WAITS) requestAnimationFrame(write);
  else write();
}
