/**
 * L'instant quitté des titres commencés, branché au kit une fois au démarrage (`setStillSource`) : le moteur dit la planche et la
 * case, le natif découpe et garde (`@tentacle-tv/core-native`).
 *
 * UNE planche à la fois : elles pèsent 1 à 2 Mo, et une carte qui n'est plus à l'écran quand son tour vient ne lit rien. En
 * économie de données, aucune ne part : la carte garde l'image du titre. Une planche refusée ne se redemande pas de la séance.
 */
import { isDataSaverActive } from "@/offline/dataSaverStore";
import { cutStill, knownStill, stillName } from "@tentacle-tv/core-native";
import { setStillSource, type StillFrame, type StillSource } from "@/kit";

export function stillQueue(cutOne: (frame: StillFrame) => Promise<string | null>, saving: () => boolean): StillSource["cut"] {
  const refused = new Set<string>();
  let last: Promise<unknown> = Promise.resolve();
  return (frame) => {
    let left = false;
    const name = stillName(frame);
    const done = last.then(async () => {
      if (left || saving() || refused.has(name)) return null;
      const uri = await cutOne(frame);
      if (!uri) refused.add(name);
      return uri;
    });
    last = done.catch(() => undefined);
    return { done, stop: () => { left = true; } };
  };
}

export function bindEngineStills(): void {
  setStillSource({ known: knownStill, cut: stillQueue(cutStill, isDataSaverActive) });
}
