/**
 * Le mouvement part à l'image qui suit l'appui. Un écran qui part d'une image se monte en deux temps :
 * l'image et la page vide d'abord (elles suffisent aux premières images, l'image couvre tout), son contenu
 * juste après, pendant qu'elle grandit ; l'image ne se lève que sur une page qui a son contenu. Sans image, il
 * n'y a rien pour couvrir : le contenu vient avec.
 */
import { startTransition, useEffect, useState } from "react";
import { fadeTo } from "../motion";
import type { MotionEntry } from "./motionEntry";

/** Le temps qu'une page montée se dessine, puis celui du fondu. */
const DRAW_MS = 60;
const REVEAL_MS = 200;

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
  const { hold, opened, image } = entry;
  useEffect(() => {
    if (!ready || opened || image === null) return undefined;
    const timer = setTimeout(() => { hold.value = fadeTo(0, REVEAL_MS); }, DRAW_MS);
    return () => clearTimeout(timer);
  }, [ready, opened, image, hold]);
  return ready;
}
