import { useCoreGesture } from "@tentacle-tv/api-client";
import { useWhoOffer } from "../who/useWhoOffer";

export interface AskAtLaunchSetting {
  /** « Qui regarde ? » proposé au démarrage (l'interrupteur). */
  proposes: boolean;
  /** Coupé : le nom du profil que l'appareil ouvrira, s'il vaut encore. */
  stayName: string | null;
  /** Rien à régler tant que la famille n'a pas répondu. */
  ready: boolean;
  set: (on: boolean) => void;
}

/** « Qui regarde ? » au démarrage, réglé par CET appareil : le jumeau de la case de l'écran. */
export function useAskAtLaunchSetting(): AskAtLaunchSetting {
  const offer = useWhoOffer();
  const gesture = useCoreGesture({
    ask: (on: boolean) => ({ domain: "family", type: "whoSetAsks", on } as const),
    show: (on, cache) => cache.patch({ domain: "family", type: "whoOffer" }, (view) => ({ ...view, proposes: on })),
  });
  return { proposes: offer?.proposes ?? true, stayName: offer?.stayName ?? null, ready: offer !== null, set: gesture.run };
}
