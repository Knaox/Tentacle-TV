/**
 * Le mouvement part à l'image qui suit l'appui. Un écran qui part d'une image se monte en deux temps :
 * l'image et la page vide d'abord (elles suffisent aux premières images, l'image couvre tout), son contenu
 * juste après, pendant qu'elle grandit. Sans image, il n'y a rien pour couvrir : le contenu vient avec.
 */
import { startTransition, useEffect, useState } from "react";
import type { MotionEntry } from "./motionEntry";

export function useDeferredContent(entry: MotionEntry): boolean {
  const [ready, setReady] = useState(entry.image === null || entry.opened);
  useEffect(() => {
    if (ready) return undefined;
    // Deux images : la première montre l'image à sa place, la seconde la voit déjà bouger.
    let second = 0;
    const first = requestAnimationFrame(() => {
      second = requestAnimationFrame(() => startTransition(() => setReady(true)));
    });
    return () => {
      cancelAnimationFrame(first);
      cancelAnimationFrame(second);
    };
  }, [ready]);
  return ready;
}
