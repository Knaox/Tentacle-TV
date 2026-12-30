import type { QueryClient } from "@tanstack/react-query";
import { JellyfinClient, setPreferencesToken, type StorageAdapter, type UuidGenerator } from "@tentacle-tv/api-client";
import { i18n } from "@tentacle-tv/shared";
import { applyBackendUrl } from "./lib/backendUrls";
import { runAuthRefreshFlow } from "./auth/sessionFlow";
import { TV_CLIENT_NAME, TV_DEVICE_NAME, TV_VERSION } from "./core/deviceIdentity";
import { applyDirectSession } from "./core/directSession";

/**
 * Le branchement du client Jellyfin au démarrage, et les polices du thème de
 * React Navigation — sortis d'`App.tsx`, qui garde l'ordre du démarrage.
 */
export const navFonts = {
  regular: { fontFamily: "System", fontWeight: "400" as const },
  medium: { fontFamily: "System", fontWeight: "500" as const },
  bold: { fontFamily: "System", fontWeight: "700" as const },
  heavy: { fontFamily: "System", fontWeight: "900" as const },
};

export function initializeBackend(
  tentacleUrl: string | null,
  { storage, uuid, queryClient }: { storage: StorageAdapter; uuid: UuidGenerator; queryClient: QueryClient },
): JellyfinClient {
  const baseUrl = tentacleUrl || "http://localhost";
  applyBackendUrl(baseUrl);

  const jellyfinUrl = `${baseUrl}/api/jellyfin`;
  // L'identité annoncée à Jellyfin : la même que celle du moteur (`core/deviceIdentity.ts`).
  const jfClient = new JellyfinClient(jellyfinUrl, storage, uuid, TV_DEVICE_NAME, TV_CLIENT_NAME, TV_VERSION);
  jfClient.followLanguage(i18n); // Jellyfin 12 : les mentions des pistes dans la langue de l'interface.
  const savedToken = storage.getItem("tentacle_token");
  if (savedToken) {
    jfClient.setAccessToken(savedToken);
    setPreferencesToken(savedToken);
  }
  // Une session DIRECTE (aucun serveur Tentacle) : le client parle à Jellyfin lui-même.
  if (!tentacleUrl) applyDirectSession(jfClient, storage);

  // setOnAuthExpired = preuve forte que le token actuel est mort (5×401 sur
  // les requêtes Jellyfin) : le verdict du serveur tranche, et seule une
  // révocation confirmée déjumelle.
  jfClient.setOnAuthExpired(() => runAuthRefreshFlow(jfClient, storage, queryClient, { softFail: false }));

  return jfClient;
}

