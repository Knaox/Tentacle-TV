import { useQuery } from "@tanstack/react-query";
import { useUserId } from "@tentacle-tv/api-client";
import type { OfflineDownloadCapabilities } from "@tentacle-tv/core/generated/OfflineDownloadCapabilities";
import { LOCAL_QUERY } from "@tentacle-tv/offline-core/react";
import { NO_CAPABILITIES, keepCapabilities } from "@/offline/sessionPhoto";
import { useConnectivity } from "@/offline/useConnectivity";

export const OFFLINE_CAPABILITIES_QUERY_KEY = "offline-capabilities";

/**
 * Les droits de mise de côté du compte — LE commutateur d'invisibilité :
 * sans le droit, aucun bouton ni dialogue n'est rendu.
 *
 * En ligne, le moteur les relit chez le fournisseur et les photographie ; hors
 * ligne, il rend cette photo, tant qu'elle n'a pas expiré.
 */
export function useOfflineCapabilities(): { capabilities: OfflineDownloadCapabilities; fromOfflineCache: boolean } {
  const userId = useUserId();
  const { state } = useConnectivity();
  const online = state === "online" || state === "checking";

  const live = useQuery({
    queryKey: [OFFLINE_CAPABILITIES_QUERY_KEY, userId],
    queryFn: () => keepCapabilities(true),
    enabled: userId !== null && online,
    staleTime: 60_000,
    gcTime: 30 * 60_000,
    placeholderData: (previous) => previous,
  });

  const cached = useQuery({
    queryKey: [OFFLINE_CAPABILITIES_QUERY_KEY, "cache", userId],
    queryFn: () => keepCapabilities(false),
    enabled: userId !== null && !online,
    staleTime: 15_000,
    ...LOCAL_QUERY,
  });

  if (userId === null) return { capabilities: NO_CAPABILITIES, fromOfflineCache: false };
  if (!online) return { capabilities: cached.data ?? NO_CAPABILITIES, fromOfflineCache: true };
  return { capabilities: live.data ?? NO_CAPABILITIES, fromOfflineCache: false };
}
