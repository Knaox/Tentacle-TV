import { useSyncExternalStore } from "react";
import type { OfflineSurfaceView } from "@tentacle-tv/core/generated/OfflineSurfaceView";
import { offlineSurface } from "@/offline/engine/mirror";
import { subscribeOfflineChanged } from "@/offline/engineRuntime";

/**
 * Ce que cette session voit du hors ligne, et ce qu'elle peut garder : le moteur le dit (`offline/runtime/surface.rs`).
 * Rien pendant un profil, rien pour un compte à qui le serveur le refuse ; en direct, la politique de Jellyfin.
 */
export const useOfflineVisibility = (): OfflineSurfaceView => useSyncExternalStore(subscribeOfflineChanged, offlineSurface, offlineSurface);
