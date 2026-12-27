import { useHomeWebSocket, usePreferencesLive, useRecoLive, useTentacleConfig } from "@tentacle-tv/api-client";

/**
 * Les canaux des écrans PAS ENCORE refaits : l'accueil, toujours monté, tient pour eux ce que le serveur pousse (ajouts,
 * recommandations, réglages d'un autre appareil). L'accueil lui-même n'en lit rien : le moteur a sa propre veille
 * (`core/liveWatch.ts`). Part avec le dernier d'entre eux (vague 4, `bascule`).
 */
export function useLegacyHomeChannels(): void {
  const token = useTentacleConfig().storage.getItem("tentacle_token");
  useHomeWebSocket({ token });
  useRecoLive({ token });
  usePreferencesLive({ token });
}
