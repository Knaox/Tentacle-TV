import { useSyncExternalStore } from "react";
import { getAppSession, getSessionEpoch, jellyfinBaseOf, subscribeAppSession, type AppSession } from "./appSession";

/** La session de l'app, suivie par React. */
export function useAppSession(): AppSession {
  return useSyncExternalStore(subscribeAppSession, getAppSession, getAppSession);
}

/** Avance quand la session change d'identité ou de jeton : une dépendance pour reconstruire un client. */
export function useSessionEpoch(): number {
  return useSyncExternalStore(subscribeAppSession, getSessionEpoch, getSessionEpoch);
}

/** Où joindre Jellyfin (photos, images) pour la session en cours ; vide sans session. */
export function useJellyfinBase(): string {
  return jellyfinBaseOf(useAppSession());
}
