/**
 * Octave (mobile) — la porte de la musique gardée et l'extension, telles que la portée les pose (`MusicOfflineScope`). Module LÉGER :
 * les rangées et les boutons le lisent sans tirer la connectivité ni les requêtes de droits. Une feuille du kit se dessine hors de
 * l'arbre d'Octave : elle lit la dernière valeur posée. Hors du mode : rien (aucun bouton, aucune marque).
 */
import { createContext, useContext, useSyncExternalStore } from "react";
import type { MusicProvider } from "@tentacle-tv/api-client";
import type { MusicOfflineSurface } from "@tentacle-tv/core/generated/octave/MusicOfflineSurface";

export interface MusicOfflineContextValue {
  surface: MusicOfflineSurface;
  provider: MusicProvider | null;
}

/** Rien ne se propose : un profil, un droit refusé, un serveur qui ne sait pas. */
export const NO_MUSIC_OFFLINE: MusicOfflineSurface = { visible: false, library: false, externalFrom: null };
const NOTHING: MusicOfflineContextValue = { surface: NO_MUSIC_OFFLINE, provider: null };

export const MusicOfflineContext = createContext<MusicOfflineContextValue | null>(null);

let last = NOTHING;
const readers = new Set<() => void>();

/** La portée dit ce qu'elle pose, et `null` en partant. */
export function publishMusicOffline(value: MusicOfflineContextValue | null): void {
  last = value ?? NOTHING;
  readers.forEach((tell) => tell());
}

const subscribe = (tell: () => void) => {
  readers.add(tell);
  return () => { readers.delete(tell); };
};
const read = () => last;

export function useMusicOfflineContext(): MusicOfflineContextValue {
  const outside = useSyncExternalStore(subscribe, read, read);
  return useContext(MusicOfflineContext) ?? outside;
}

export function useOfflineSurface(): MusicOfflineSurface {
  return useMusicOfflineContext().surface;
}
