import { useSyncExternalStore } from "react";
import { getAppSession, jellyfinBaseOf, subscribeAppSession, type AppSession } from "./appSession";

/** La session de l'app, suivie par React. */
export function useAppSession(): AppSession {
  return useSyncExternalStore(subscribeAppSession, getAppSession, getAppSession);
}

/** Où joindre Jellyfin (photos, images) pour la session en cours ; vide sans session. */
export function useJellyfinBase(): string {
  return jellyfinBaseOf(useAppSession());
}
