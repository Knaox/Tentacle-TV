import { useHomeWebSocket, usePreferencesLive, useTentacleConfig } from "@tentacle-tv/api-client";

/**
 * Les canaux des écrans PAS ENCORE refaits : l'accueil, toujours monté, tient pour eux ce que le serveur pousse (ajouts,
 * réglages d'un autre appareil). L'accueil lui-même n'en lit rien : le moteur a sa propre veille
 * (`core/liveWatch.ts`). Rien n'y suit plus `reco:update` : la page des recommandations se lit au moteur, qui la relit à la
 * visite suivante. Un serveur d'avant 1.61 l'annonce à CHAQUE lecture quand les recommandations sont coupées : relire à
 * l'annonce, c'était tourner sans fin, app derrière comprise. Part avec le dernier d'entre eux (vague 4, `bascule`).
 */
export function useLegacyHomeChannels(): void {
  const token = useTentacleConfig().storage.getItem("tentacle_token");
  useHomeWebSocket({ token });
  usePreferencesLive({ token });
}
