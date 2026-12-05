/**
 * Octave mobile — LANCER une liste depuis un titre, la règle du hors ligne
 * comprise (`offlinePlayableQueue`, axe m5) : en ligne, la liste telle quelle ;
 * hors ligne, ses seuls titres gardés sur l'appareil, en partant du titre
 * touché s'il l'est. Rien de lisible : rien ne part.
 */

import type { MusicTrack } from "@tentacle-tv/shared/music";
import { announceUnavailableTrack, isTrackUnavailable, markPlayerSuggested, playTrackGesture, rowClickAction, type OctavePlayer, type QueueState } from "@tentacle-tv/shared/octave";

/** La file retouchée au lancement (les suggestions d'une playlist au bout, S1205) ; rien : la file telle quelle. */
export type QueueShape = (queue: QueueState) => QueueState;
import { offlinePlayableQueue } from "../../offline/useOfflineMusic";

export function playFrom(player: OctavePlayer | null, tracks: readonly MusicTrack[], index: number, contextId: string | null, shape?: QueueShape): void {
  if (!player) return;
  const queue = offlinePlayableQueue(tracks, index);
  if (queue) player.playList(queue.tracks, queue.index, contextId, shape);
}

/**
 * Un geste qui vise CE titre (tuile, ligne du « déjà écouté », meilleur résultat) : la liste depuis lui — un titre
 * illisible (lot « ol ») n'ouvre que sa feuille, jamais la liste depuis le suivant. « Lire » une liste entière reste
 * `playFrom` (le premier lisible).
 */
export function playTrack(player: OctavePlayer | null, tracks: readonly MusicTrack[], index: number, contextId: string | null): void {
  playTrackGesture(tracks, index, isTrackUnavailable, (list, i) => playFrom(player, list, i, contextId), announceUnavailableTrack);
}

/**
 * Toucher la RANGÉE d'un titre (la règle du bureau, `pages/rowClick.ts`) : le titre en cours de cette liste se met
 * en pause ou reprend ; tout autre lance la liste depuis lui (`playFrom`) — un titre indisponible ne lance rien, l'avis
 * le dit (`unavailableTrack.ts`).
 */
export function playRow(player: OctavePlayer | null, tracks: readonly MusicTrack[], index: number, contextId: string, shape?: QueueShape): void {
  if (!player) return;
  const { current, queue } = player.snapshot.get();
  const track = tracks[index];
  const action = rowClickAction(track?.key, current?.key ?? null, queue.contextId, contextId, !!track && isTrackUnavailable(track));
  if (action === "unavailable") announceUnavailableTrack(track ?? null);
  else if (action === "toggle") player.togglePlay();
  else playFrom(player, tracks, index, contextId, shape);
}

/**
 * Une rangée d'une playlist ENRICHIE (M-18) : comme `playRow`, et les titres suggérés de la liste sont marqués dans
 * la file (`suggested` : la lecture continue ne s'en sert pas comme graines, rien ne les garde).
 */
export function playEnrichedRow(player: OctavePlayer | null, tracks: readonly MusicTrack[], index: number, contextId: string, suggested: ReadonlySet<string>, shape?: QueueShape): void {
  playRow(player, tracks, index, contextId, shape);
  if (player) markPlayerSuggested(player, contextId, suggested);
}
