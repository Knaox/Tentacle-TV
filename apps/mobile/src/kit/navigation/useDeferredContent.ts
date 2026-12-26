/**
 * Le mouvement part à l'image qui suit l'appui. Un écran qui part d'une image se monte en deux temps :
 * l'image et la page vide d'abord (elles suffisent aux premières images, l'image couvre tout), son contenu
 * juste après, pendant qu'elle grandit ; l'image ne se lève que sur une page qui a son contenu, et son décor affiché
 * si elle s'ouvre sur un décor (`sceneGate`). Sans image, il n'y a rien pour couvrir : le contenu vient avec.
 */
import { startTransition, useEffect, useState } from "react";
import { fadeTo } from "../motion";
import type { MotionEntry } from "./motionEntry";
import { PATIENCE_MS } from "./sceneGate";
import { fillsScene, type Stage } from "./zoomGeometry";

/** Le temps qu'une page montée se dessine, puis celui du fondu. */
const DRAW_MS = 60;
const REVEAL_MS = 200;

export function useDeferredContent(entry: MotionEntry, stage: Stage): boolean {
  const { hold, opened, image, scene, departure, aspect } = entry;
  const fills = fillsScene(aspect, stage);
  const [ready, setReady] = useState(entry.image === null || entry.opened);
  useEffect(() => {
    if (ready) return undefined;
    // Deux images après le départ : celle qui s'envole bouge et sa carte s'est cachée quand la page commence à se construire.
    let frame = 0;
    const giveUp = departure.then(() => {
      frame = requestAnimationFrame(() => {
        frame = requestAnimationFrame(() => startTransition(() => setReady(true)));
      });
    });
    return () => {
      giveUp();
      cancelAnimationFrame(frame);
    };
  }, [ready, departure]);
  useEffect(() => {
    if (!ready || opened || image === null) return undefined;
    const reveal = () => { hold.value = fadeTo(0, REVEAL_MS); };
    if (scene) return scene.wait(reveal, fills ? PATIENCE_MS : 0);
    const timer = setTimeout(reveal, DRAW_MS);
    return () => clearTimeout(timer);
  }, [ready, opened, image, scene, fills, hold]);
  return ready;
}
