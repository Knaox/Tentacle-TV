/**
 * Octave (mobile) — la musique gardée vue par l'interface (`keptMusic.ts`) : la
 * liste entière, ou l'état d'un titre (la rangée ne se redessine que si SON état change).
 */

import { useSyncExternalStore } from "react";
import type { KeptMusicTrack } from "@tentacle-tv/offline-core";
import { localCoversByUrl, shownArtworkUrl, type KeptMusicState } from "@tentacle-tv/offline-core/music";
import { useOfflineMode } from "../../offline/useOfflineMode";
import { keptMusicResourceUri } from "./engineMusic";
import { keptMusicStore, subscribeKeptMusic } from "./keptMusic";

export function useKeptMusic(): KeptMusicState {
  return useSyncExternalStore(subscribeKeptMusic, keptMusicStore.state, keptMusicStore.state);
}

/** Ce qu'une PAGE montre de la musique gardée : les titres, leur état, leur pochette. Les octets d'un transfert n'y changent rien. */
let shownState: KeptMusicState = keptMusicStore.state();

function keptShown(): KeptMusicState {
  const now = keptMusicStore.state();
  if (now === shownState) return shownState;
  const same = now.loaded === shownState.loaded && now.userId === shownState.userId && now.collections === shownState.collections
    && sameCovers(shownState.tracks, now.tracks) && now.tracks.every((track, at) => track.status === shownState.tracks[at]!.status && track.trackKey === shownState.tracks[at]!.trackKey);
  if (!same) shownState = now;
  return shownState;
}

export function useKeptShown(): KeptMusicState {
  return useSyncExternalStore(subscribeKeptMusic, keptShown, keptShown);
}

/** La pochette gardée sur l'appareil avec ce titre (fichier local), sinon `null` : lue comme une chaîne. */
export function useKeptCover(trackKey: string): string | null {
  const read = () => keptMusicStore.state().byKey.get(trackKey)?.coverRel ?? null;
  const rel = useSyncExternalStore(subscribeKeptMusic, read, read);
  return rel ? keptMusicResourceUri(rel) : null;
}

export function useKeptTrack(trackKey: string): KeptMusicTrack | null {
  const read = () => keptMusicStore.state().byKey.get(trackKey) ?? null;
  return useSyncExternalStore(subscribeKeptMusic, read, read);
}

/** La table « adresse du serveur → pochette gardée », refaite seulement quand une pochette gardée change : des octets qui arrivent n'en changent aucune. */
let coversFor: KeptMusicState | null = null;
let covers: ReadonlyMap<string, string> = new Map();

function sameCovers(a: readonly KeptMusicTrack[], b: readonly KeptMusicTrack[]): boolean {
  return a.length === b.length && a.every((track, at) => track === b[at] || (track.coverRel === b[at]!.coverRel && track.trackJson === b[at]!.trackJson));
}

function keptCoversByUrl(): ReadonlyMap<string, string> {
  const state = keptMusicStore.state();
  if (state !== coversFor) {
    if (coversFor === null || !sameCovers(coversFor.tracks, state.tracks)) covers = localCoversByUrl(state.tracks, keptMusicResourceUri);
    coversFor = state;
  }
  return covers;
}

/** La pochette à montrer pour une adresse du serveur (`shownArtworkUrl`) : hors ligne, la gardée d'abord. */
export function keptArtworkFor(url: string | null | undefined, offline: boolean): string | null {
  return shownArtworkUrl(url, keptCoversByUrl(), offline);
}

/** La pochette gardée pour cette adresse, ou `null` (pour le pont audio : l'écran verrouillé, en ligne aussi). */
export function keptCoverForUrl(url: string | null | undefined): string | null {
  return url ? (keptCoversByUrl().get(url) ?? null) : null;
}

/** Le crochet : l'adresse à montrer, relue quand la musique gardée ou la connectivité change. */
export function useShownArtworkUrl(url: string | null | undefined): string | null {
  const offline = useOfflineMode();
  const read = () => keptArtworkFor(url, offline);
  return useSyncExternalStore(subscribeKeptMusic, read, read);
}
