/**
 * Octave mobile — LANCER une liste depuis un titre, la règle du hors ligne
 * comprise (`offlinePlayableQueue`) : en ligne, la liste telle quelle ;
 * hors ligne, ses seuls titres gardés sur l'appareil, en partant du titre
 * touché s'il l'est. Rien de lisible : rien ne part.
 */

import type { MusicTrack } from "@tentacle-tv/shared/music";
import { playTrackGesture, rowClickAction } from "@tentacle-tv/shared/octave";
import { announceUnavailableTrack } from "../../gestures/unavailable";
import { offlinePlayableQueue } from "../../offline/useOfflineMusic";
import { musicView } from "../../player";
import type { PagesPlayer } from "./pagesPlayer";
import { isRowGreyed } from "./rowPlayability";

export function playFrom(player: PagesPlayer | null, tracks: readonly MusicTrack[], index: number, contextId: string | null): void {
  if (!player) return;
  const queue = offlinePlayableQueue(tracks, index);
  if (queue) player.playList(queue.tracks, queue.index, contextId);
}

/**
 * Un geste qui vise CE titre (tuile, ligne du « déjà écouté », meilleur résultat) : la liste depuis lui — un titre
 * illisible (lot « ol ») n'ouvre que sa feuille, jamais la liste depuis le suivant. « Lire » une liste entière reste
 * `playFrom` (le premier lisible).
 */
export function playTrack(player: PagesPlayer | null, tracks: readonly MusicTrack[], index: number, contextId: string | null): void {
  playTrackGesture(tracks, index, isRowGreyed, (list, i) => playFrom(player, list, i, contextId), announceUnavailableTrack);
}

/**
 * Toucher la RANGÉE d'un titre (la règle du bureau, `pages/rowClick.ts`) : le titre en cours de cette liste se met
 * en pause ou reprend ; tout autre lance la liste depuis lui (`playFrom`) — un titre indisponible ne lance rien, l'avis
 * le dit (`unavailableTrack.ts`).
 */
export function playRow(player: PagesPlayer | null, tracks: readonly MusicTrack[], index: number, contextId: string): void {
  if (!player) return;
  const { snapshot, contextId: playing } = musicView.get();
  const track = tracks[index];
  const action = rowClickAction(track?.key, snapshot.current?.key ?? null, playing, contextId, !!track && isRowGreyed(track));
  if (action === "unavailable") announceUnavailableTrack(track ?? null);
  else if (action === "toggle") player.toggle();
  else playFrom(player, tracks, index, contextId);
}

/**
 * Les titres d'une playlist ENRICHIE (M-18), ses suggestions marquées : la lecture continue ne s'en sert pas comme
 * graines, et rien ne les garde (le moteur lit cette marque, `enrichSuggestionId`).
 */
export function markSuggested(tracks: readonly MusicTrack[], suggested: ReadonlySet<string>): readonly MusicTrack[] {
  if (suggested.size === 0) return tracks;
  return tracks.map((track) => (suggested.has(track.key) ? { ...track, enrichSuggestionId: track.key } : track));
}
