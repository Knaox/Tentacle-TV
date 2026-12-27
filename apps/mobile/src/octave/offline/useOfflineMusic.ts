/**
 * Octave (mobile) — ce que les pages (m3, m4) lisent quand le réseau manque,
 * d'après les règles communes (`playableNow`, `playableQueue`, `searchKept`) :
 *   - `useTrackPlayable(clé)` : une rangée atténuée et inerte hors ligne si son titre n'est pas gardé ;
 *   - `offlinePlayableQueue(tracks, index)` : la file à remettre au lecteur (hors ligne, les titres gardés) ;
 *   - `useKeptSearch(query)` : la recherche dans la musique gardée (hors ligne, à côté des recherches déjà faites).
 * En ligne : tout se lit, rien ne change.
 */

import { useMemo, useSyncExternalStore } from "react";
import { deviceModel, playableNow, playableQueue, searchKept, type KeptSearchResult } from "@tentacle-tv/offline-core/music";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { isOfflineMode } from "../../offline/connectivityStore";
import { keptMusicResourceUri } from "./engineMusic";
import { useOfflineMode } from "../../offline/useOfflineMode";
import { keptMusicStore, subscribeKeptMusic } from "./keptMusic";
import { useKeptShown } from "./useKeptMusic";

export function useTrackPlayable(trackKey: string): boolean {
  const offline = useOfflineMode();
  // Lu comme un oui ou un non : un titre qui arrive ne redessine que SA rangée, jamais toutes celles de l'app.
  const read = () => playableNow(trackKey, offline, keptMusicStore.state().byKey);
  return useSyncExternalStore(subscribeKeptMusic, read, read);
}

/** La file à lancer (lu sans React : au toucher). `null` : rien de lisible hors ligne. */
export function offlinePlayableQueue(tracks: readonly MusicTrack[], index: number): { tracks: MusicTrack[]; index: number } | null {
  return playableQueue(tracks, index, isOfflineMode(), keptMusicStore.state().byKey);
}

export function useKeptSearch(query: string): KeptSearchResult {
  const kept = useKeptShown();
  const model = useMemo(
    () => deviceModel(kept.tracks, kept.collections, keptMusicResourceUri, { completeOnly: true, resolve: (key) => kept.byKey.get(key) }),
    [kept.tracks, kept.collections, kept.byKey],
  );
  return useMemo(() => searchKept(model.tracks, model.collections, query), [model, query]);
}
