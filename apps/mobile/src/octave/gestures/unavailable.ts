/**
 * Octave mobile — ce qui ne se LIT pas, touché : un titre (sa feuille dit pourquoi) ou un album (la sienne propose de le
 * récupérer). Deux demandes minuscules, rendues par l'hôte des pages.
 */
import { useSyncExternalStore } from "react";
import type { MusicAlbum, MusicTrack } from "@tentacle-tv/shared/music";

type TrackListener = (track: MusicTrack | null) => void;
const onTrack = new Set<TrackListener>();

/** Un geste a visé un titre illisible ; `null` : on ne sait pas lequel. */
export function announceUnavailableTrack(track: MusicTrack | null = null): void {
  for (const listener of [...onTrack]) listener(track);
}

export function onUnavailableTrack(listener: TrackListener): () => void {
  onTrack.add(listener);
  return () => { onTrack.delete(listener); };
}

let album: MusicAlbum | null = null;
const listeners = new Set<() => void>();
const show = (next: MusicAlbum | null) => {
  album = next;
  listeners.forEach((listener) => listener());
};
const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
};
const read = () => album;

export const openUnavailableAlbum = (one: MusicAlbum): void => show(one);
export const closeUnavailableAlbum = (): void => show(null);
export const useUnavailableAlbum = (): MusicAlbum | null => useSyncExternalStore(subscribe, read, read);
