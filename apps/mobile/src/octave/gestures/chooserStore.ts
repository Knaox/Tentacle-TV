/**
 * Octave mobile — « Ajouter à une playlist », demandé d'une feuille, d'un lecteur, d'une sélection : pour quels titres, dans
 * l'ordre de leur liste. L'hôte des pages rend la feuille.
 */
import { useSyncExternalStore } from "react";
import type { MusicTrack } from "@tentacle-tv/shared/music";

let current: readonly MusicTrack[] | null = null;
const listeners = new Set<() => void>();
const emit = () => listeners.forEach((listener) => listener());
const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
};
const read = () => current;

export function openPlaylistChooser(tracks: MusicTrack | readonly MusicTrack[]): void {
  const asked = Array.isArray(tracks) ? (tracks as readonly MusicTrack[]) : [tracks as MusicTrack];
  if (asked.length === 0) return;
  current = asked;
  emit();
}

export function closePlaylistChooser(): void {
  current = null;
  emit();
}

export const usePlaylistChooser = (): readonly MusicTrack[] | null => useSyncExternalStore(subscribe, read, read);
