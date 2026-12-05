/**
 * Octave — la RÉPÉTITION et l'ALÉATOIRE retenus par l'APPAREIL (vague 4M, M-17) : Damien les règle une fois, et
 * ils reviennent au lancement suivant — même l'application fermée pour de bon, même la file vidée (« Arrêter »).
 * La reprise d'une session (`octaveResume.ts`) ne vaut que dans le même lancement : elle ne suffisait pas.
 *
 * Ce module ne fait que lire et écrire une clé d'appareil ; la file les porte (`QueueState.shuffle`, `.repeat`) et
 * `playList` les reprend pour chaque nouveau contexte. Le web et le mobile le branchent sur leur stockage.
 *
 * ⚠️ Clé traversée par une chaîne (`tentacle_octave_play_modes`) : jamais renommée.
 */

import type { SyncStorage } from "./engine/crossfadeSetting";
import type { OctavePlayer } from "./octavePlayer";
import type { RepeatMode } from "./queueModel";

export const OCTAVE_PLAY_MODES_KEY = "tentacle_octave_play_modes";

export interface PlayModes {
  shuffle: boolean;
  repeat: RepeatMode;
}

export const DEFAULT_PLAY_MODES: PlayModes = { shuffle: false, repeat: "off" };

/** La valeur gardée → les modes en vigueur ; illisible ou absente : le défaut (rien de répété, rien de battu). */
export function parsePlayModes(raw: string | null | undefined): PlayModes {
  try {
    const value = JSON.parse(raw ?? "null") as Partial<PlayModes> | null;
    if (!value || typeof value !== "object") return DEFAULT_PLAY_MODES;
    const repeat: RepeatMode = value.repeat === "all" || value.repeat === "one" ? value.repeat : "off";
    return { shuffle: value.shuffle === true, repeat };
  } catch {
    return DEFAULT_PLAY_MODES;
  }
}

export function serializePlayModes(modes: PlayModes): string {
  return JSON.stringify({ shuffle: modes.shuffle, repeat: modes.repeat });
}

/**
 * Pose les modes retenus dans un lecteur NEUF (avant la reprise de session, qui porte les siens), puis écrit chaque
 * changement. Rend le désabonnement. Un stockage refusé n'empêche rien : le choix vaut jusqu'au lancement suivant.
 */
export function attachPlayModes(player: OctavePlayer, storage: SyncStorage): () => void {
  let stored: PlayModes = DEFAULT_PLAY_MODES;
  try {
    stored = parsePlayModes(storage.getItem(OCTAVE_PLAY_MODES_KEY));
  } catch {
    /* stockage illisible : le défaut */
  }
  const queue = player.snapshot.get().queue;
  if (queue.shuffle !== stored.shuffle || queue.repeat !== stored.repeat) {
    player.snapshot.update({ queue: { ...queue, shuffle: stored.shuffle, repeat: stored.repeat } });
  }
  let last: PlayModes = stored;
  return player.snapshot.subscribe(() => {
    const { shuffle, repeat } = player.snapshot.get().queue;
    if (shuffle === last.shuffle && repeat === last.repeat) return;
    last = { shuffle, repeat };
    try {
      storage.setItem(OCTAVE_PLAY_MODES_KEY, serializePlayModes(last));
    } catch {
      /* stockage plein ou refusé */
    }
  });
}

/**
 * « Lecture continue » (M-17) : ALLUMÉE par défaut (décision du coordinateur) — seul « 0 » la coupe. Le réglage
 * n'est montré (et n'agit) que si le serveur déclare les suggestions (capacité `music.suggestions`).
 * ⚠️ Clé traversée par une chaîne (`tentacle_octave_continuous`) : jamais renommée.
 */
export const OCTAVE_CONTINUOUS_KEY = "tentacle_octave_continuous";

export function octaveContinuousOn(raw: string | null | undefined): boolean {
  return raw !== "0";
}
