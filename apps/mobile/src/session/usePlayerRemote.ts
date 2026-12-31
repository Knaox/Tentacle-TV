import { useCoreEvent } from "@tentacle-tv/api-client";
import { applyRemoteGesture, type RemoteTarget } from "./remoteGesture";

/**
 * Le lecteur mobile sous la télécommande de Jellyfin — son tableau de bord, ou celui de Tentacle : pause, reprise, arrêt, saut,
 * épisode voisin, pistes. Le moteur la reçoit par le canal du serveur, ou par la socket du compte en direct. La cible est relue à
 * chaque geste : l'appelant peut la recréer à chaque rendu.
 */
export function usePlayerRemote(target: RemoteTarget): void {
  useCoreEvent("session", "remote", ({ gesture }) => applyRemoteGesture(target, gesture));
}
