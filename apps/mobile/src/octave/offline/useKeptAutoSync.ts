/**
 * Octave (mobile) — la tenue à jour des playlists gardées (et des titres likés
 * gardés) : l'exécutant COMMUN au bureau (`startKeptAutoSync`), branché sur le
 * moteur du mobile et les requêtes d'api-client. Ne tourne que si le réglage de
 * l'appareil est allumé (défaut), que le compte de l'appareil peut garder
 * (jamais une session de profil) et que le serveur répond ; la reconnexion la
 * relance (relevé complet). Jamais un relevé en boucle : les évènements
 * `music:*` la réveillent (`signalMusicEvent`).
 */

import { useEffect, useRef } from "react";
import { fetchExternalPlaylist, fetchPendingMusic, libraryMatchRequest, musicApi, musicRouteUrl, musicSuggestionsApi, useServerCapability, type MusicProvider } from "@tentacle-tv/api-client";
import { autoSyncActive, externalKeepPath, startKeptAutoSync, type MusicOfflineSurface, type SyncReadApi } from "@tentacle-tv/offline-core/music";
import { useConnectivity } from "../../offline/useConnectivity";
import { fetchMusicOfflinePlan, keepActions, keptMusicStore } from "./keptMusic";

/** Les requêtes de la tenue à jour : celles du bureau (api-client). */
export const mobileSyncReadApi: SyncReadApi<MusicProvider> = {
  playlist: (id) => musicApi.playlist(id),
  externalPlaylist: (provider, id) => fetchExternalPlaylist(provider, id),
  pending: (provider) => fetchPendingMusic(provider),
  matchRequest: (tracks) => libraryMatchRequest(tracks, []),
  match: (request) => musicApi.match(request),
  plan: fetchMusicOfflinePlan,
  liked: (cursor, limit) => musicApi.liked(cursor, limit),
};

export function useKeptAutoSync(surface: MusicOfflineSurface, provider: MusicProvider | null, on: boolean): void {
  const { state } = useConnectivity();
  const active = autoSyncActive(on, surface, state);
  const live = useRef({ surface, provider });
  live.current = { surface, provider };
  // « Enrichir » (M-18) : seulement face à un serveur qui le déclare — sinon aucune requête, la playlist seule.
  const enrichCapable = useServerCapability("music.enrich");
  const enrichRef = useRef(enrichCapable);
  enrichRef.current = enrichCapable;

  useEffect(() => {
    if (!active) return;
    return startKeptAutoSync({
      store: keptMusicStore,
      actions: keepActions,
      api: {
        ...mobileSyncReadApi,
        // Une playlist gardée et enrichie garde aussi ses suggestions `keepOffline` (assez d'écoutes complètes).
        enrich: async (id) => {
          if (!enrichRef.current) return null;
          const state = await musicSuggestionsApi.enrich(id);
          return state.offered && state.enabled ? state.suggestions : null;
        },
      },
      current: () => ({ ...live.current, externalPath: externalKeepPath(live.current.provider, musicRouteUrl) }),
    });
  }, [active]);
}
