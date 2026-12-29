/** Octave (mobile) — la musique gardée vue par une rangée : elle ne se redessine que si SON titre, ou SA pochette, change. */
import { useSyncExternalStore } from "react";
import type { KeptRowMark } from "@tentacle-tv/core/generated/octave/KeptRowMark";
import { useOfflineMode } from "../../offline/useOfflineMode";
import { isKept, keptCoverForUrl, keptIsMoving, keptMark, subscribeKeptMusic } from "./keptMusic";

export { keptCoverForUrl } from "./keptMusic";

export function useKeptMark(trackKey: string): KeptRowMark | null {
  const read = () => keptMark(trackKey);
  return useSyncExternalStore(subscribeKeptMusic, read, read);
}

/** La pochette gardée sur l'appareil avec ce titre, sinon `null`. */
export function useKeptCover(trackKey: string): string | null {
  const read = () => keptMark(trackKey)?.cover ?? null;
  return useSyncExternalStore(subscribeKeptMusic, read, read);
}

/** Des titres partent en ce moment, ou attendent leur tour. */
export const useKeptMoving = (): boolean => useSyncExternalStore(subscribeKeptMusic, keptIsMoving, keptIsMoving);

/** Une rangée atténuée et inerte sans réseau si son titre n'est pas gardé ; en ligne, tout se lit. */
export function useTrackPlayable(trackKey: string): boolean {
  const offline = useOfflineMode();
  const read = () => !offline || isKept(trackKey);
  return useSyncExternalStore(subscribeKeptMusic, read, read);
}

/** La pochette à montrer pour une adresse du serveur : hors ligne, la gardée d'abord. */
const shown = (url: string | null | undefined, offline: boolean): string | null => (offline ? keptCoverForUrl(url) : null) ?? url ?? null;

export function useShownArtworkUrl(url: string | null | undefined): string | null {
  const offline = useOfflineMode();
  const read = () => shown(url, offline);
  return useSyncExternalStore(subscribeKeptMusic, read, read);
}
