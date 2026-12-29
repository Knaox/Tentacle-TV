/**
 * Un geste de la télécommande — le tableau de bord de Jellyfin, ou celui de Tentacle — appliqué au lecteur en cours. Le moteur a
 * déjà traduit la commande (`core/…/session/remote.rs`) : de combien reculer, quelle piste. Module PUR, testé.
 */
import type { SessionRemoteGesture } from "@tentacle-tv/core/generated/SessionRemoteGesture";

/** Ce que le lecteur sait faire ; un geste qu'il n'a pas est ignoré. */
export interface RemoteTarget {
  /** Quitter le lecteur, comme son bouton retour. */
  stop: () => void;
  pause?: () => void;
  play?: () => void;
  isPaused?: () => boolean;
  seekTo?: (seconds: number) => void;
  positionSeconds?: () => number;
  next?: () => void;
  previous?: () => void;
  audio?: (index: number) => void;
  /** `null` : sous-titres coupés. */
  subtitle?: (index: number | null) => void;
}

export function applyRemoteGesture(target: RemoteTarget, gesture: SessionRemoteGesture): void {
  switch (gesture.kind) {
    case "stop": return target.stop();
    case "pause": return target.pause?.();
    case "play": return target.play?.();
    case "togglePause": return target.isPaused?.() ? target.play?.() : target.pause?.();
    case "seekTo": return target.seekTo?.(gesture.seconds);
    case "seekBy": return target.positionSeconds ? target.seekTo?.(Math.max(0, target.positionSeconds() + gesture.seconds)) : undefined;
    case "next": return target.next?.();
    case "previous": return target.previous?.();
    case "audioTrack": return target.audio?.(gesture.index);
    case "subtitleTrack": return target.subtitle?.(gesture.index);
  }
}
