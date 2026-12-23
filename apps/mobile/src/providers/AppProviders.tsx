import React, { useEffect, useLayoutEffect, useMemo } from "react";
import { AppState } from "react-native";
import { QueryClient, QueryClientProvider, focusManager, useQueryClient } from "@tanstack/react-query";
import { whenTentacleNeeded } from "@/octave/launch/tentacleHold";

// Refetch les queries stale quand l'app revient au premier plan
focusManager.setEventListener((handleFocus) => {
  const sub = AppState.addEventListener("change", (state) => {
    handleFocus(state === "active");
  });
  return () => sub.remove();
});
import {
  TentacleConfigContext,
  JellyfinClientContext,
  JellyfinClient,
  useJellyfinClient,
  useStreamingConfig,
  STREAMING_CONFIG_QUERY_KEY,
  setPreferencesBackendUrl,
  setPreferencesToken,
  setPairingToken,
  setConfigBackendUrl,
  setStreamingConfigBackendUrl,
  primeBitrateMeasure,
  setNotificationsBackendUrl,
  setPushBackendUrl,
  setPushToken,
  setTicketsBackendUrl,
  setPairingBackendUrl,
  setShareLinkBackendUrl,
  setShareLinkToken,
  setWsBackendUrl,
  hydrateQueryClient,
  attachQueryPersister,
  HOME_PERSIST_WHITELIST,
  RECO_PAGE_KEY,
  resyncPlaybackSettings,
  resyncStillWatching,
  rehydrateStillWatching,
  notifyUserChange,
} from "@tentacle-tv/api-client";
import { i18n } from "@tentacle-tv/shared";
import AsyncStorage from "@react-native-async-storage/async-storage";
import { MOBILE_CLIENT_NAME, MOBILE_DEVICE_NAME, MOBILE_VERSION } from "@/core/deviceIdentity";
import { useAuthRefresh } from "@/auth/useAuthRefresh";
import type { StorageAdapter, UuidGenerator } from "@tentacle-tv/api-client";
import { ThemeProvider } from "@/theme";
import { PushRegistrationSync } from "@/hooks/usePushRegistration";
import { TranscodeCleanupSync } from "@/providers/TranscodeCleanupSync";
import { SessionChannelSync } from "@/session/SessionChannelSync";
import { useSessionEpoch } from "@/family/profiles/sessionEpoch";
import { StorageReadyContext } from "./StorageReadyContext";
import { MOBILE_BITRATE_MEASURE } from "@/utils/bitrateMeasureOptions";

interface AppProvidersProps {
  storage: StorageAdapter;
  uuid: UuidGenerator;
  serverUrl: string | null;
  /** Vrai une fois `storage.hydrate()` terminé : le client relit alors son
   *  identité d'appareil, capturée à la construction sur un cache encore vide. */
  storageReady: boolean;
  children: React.ReactNode;
}

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 5 * 60 * 1000,
      gcTime: 30 * 60 * 1000, // aligné avec web — cache plus long pour la home
      retry: 1,
    },
  },
});

// Cold start instantané : hydrate le cache depuis AsyncStorage avant le premier
// render. Le WebSocket pousse les vrais ajouts récents en parallèle.
const mobilePersistStorage = {
  getItem: (k: string) => AsyncStorage.getItem(k),
  setItem: (k: string, v: string) => AsyncStorage.setItem(k, v),
  removeItem: (k: string) => AsyncStorage.removeItem(k),
};
// Les hubs de l'accueil, plus la page de recommandations (~150 Ko par filtre,
// une ou deux en pratique — AsyncStorage en offre 2 Mo) : les rangées reco se
// rendent d'un coup au démarrage, comme sur le web.
const MOBILE_PERSIST_WHITELIST = [...HOME_PERSIST_WHITELIST, RECO_PAGE_KEY] as const;
// Lancement en Octave : la relecture du cache des films attend qu'on quitte la
// musique (ou le repos). Le persisteur ne s'attache qu'APRÈS elle : attaché
// avant, sa première sauvegarde réécrirait un cache vide par-dessus le disque.
whenTentacleNeeded(() => {
  void hydrateQueryClient(queryClient, mobilePersistStorage, {
    whitelist: MOBILE_PERSIST_WHITELIST,
  }).finally(() => {
    attachQueryPersister(queryClient, mobilePersistStorage, {
      whitelist: MOBILE_PERSIST_WHITELIST,
    });
  });
});

export function AppProviders({ storage, uuid, serverUrl, storageReady, children }: AppProvidersProps) {
  // Une bascule de profil (Famille, `family/profiles/switchSession.ts`) fait avancer l'époque :
  // le client renaît au nom du nouveau jeton, comme le rechargement de page du bureau.
  const sessionEpoch = useSessionEpoch();
  const client = useMemo(() => {
    const jellyfinBase = serverUrl ? `${serverUrl}/api/jellyfin` : "";
    // L'identité annoncée à Jellyfin : la même que celle du moteur (`core/deviceIdentity.ts`).
    const c = new JellyfinClient(jellyfinBase, storage, uuid, MOBILE_DEVICE_NAME, MOBILE_CLIENT_NAME, MOBILE_VERSION);
    // Jellyfin 12 nomme pistes et libellés dans la langue de l'interface (Accept-Language).
    c.followLanguage(i18n);
    const token = storage.getItem("tentacle_token");
    if (token) c.setAccessToken(token);
    return c;
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [serverUrl, sessionEpoch]);

  // L'hydratation du stockage finit APRÈS la construction du client (premier
  // rendu) : il relit ici la graine et l'identité adoptée persistées — sans
  // quoi l'appareil changerait d'identité Jellyfin à chaque lancement. De même
  // « Vous regardez encore ? », si son magasin est né avant : sa copie locale
  // (le réglage, la preuve que le serveur le connaît) vaut pour le hors ligne.
  useEffect(() => {
    if (!storageReady) return;
    client.rehydrateIdentity();
    rehydrateStillWatching();
  }, [storageReady, client]);

  // Rafraîchissement du jeton : à l'expiration signalée par le client et au
  // retour au premier plan (cf. auth/useAuthRefresh)
  useAuthRefresh({ client, storage, serverUrl, queryClient });

  // Les adresses du serveur AVANT les requêtes des enfants : leurs effets
  // passent avant ceux du parent, mais après TOUS les effets de mise en page.
  // Posées dans un `useEffect`, la config du direct partait sans hôte au
  // démarrage à froid (« /api/config/streaming » relatif, échec sans
  // nouvel essai) — et tout passait par le proxy jusqu'au retour au premier plan.
  useLayoutEffect(() => {
    if (!serverUrl) return;
    client.setBaseUrl(`${serverUrl}/api/jellyfin`);
    setPreferencesBackendUrl(serverUrl);
    setConfigBackendUrl(serverUrl);
    setStreamingConfigBackendUrl(serverUrl);
    setNotificationsBackendUrl(serverUrl);
    setPushBackendUrl(serverUrl);
    setTicketsBackendUrl(serverUrl);
    setPairingBackendUrl(serverUrl);
    setShareLinkBackendUrl(serverUrl);
    setWsBackendUrl(serverUrl);

    const token = storage.getItem("tentacle_token");
    if (token) {
      client.setAccessToken(token);
      setPreferencesToken(token);
      setShareLinkToken(token); setPairingToken(token); setPushToken(token);
    }
  }, [serverUrl, client, storage]);

  // Après une bascule de profil : les réglages du COMPTE (lecture, « Vous regardez encore ? »)
  // sont ceux du nouveau profil, relus aussitôt — jamais ceux du précédent gardés en cache.
  useEffect(() => {
    if (sessionEpoch === 0 || !storageReady) return;
    resyncPlaybackSettings();
    resyncStillWatching();
    // `useUserId` (api-client) relit le compte stocké : celui du nouveau profil.
    notifyUserChange();
  }, [sessionEpoch, storageReady]);

  const configValue = useMemo(
    () => ({ storage, uuid }),
    [storage, uuid],
  );

  return (
    <QueryClientProvider client={queryClient}>
      <ThemeProvider storage={storage}>
        <TentacleConfigContext.Provider value={configValue}>
          <StorageReadyContext.Provider value={storageReady}>
          <JellyfinClientContext.Provider value={client}>
            <DirectStreamingSync storage={storage} />
            <SessionChannelSync token={storageReady && serverUrl ? storage.getItem("tentacle_token") : null} />
            <PushRegistrationSync storage={storage} serverUrl={serverUrl} />
            <TranscodeCleanupSync serverUrl={serverUrl} />
            {children}
          </JellyfinClientContext.Provider>
          </StorageReadyContext.Provider>
        </TentacleConfigContext.Provider>
      </ThemeProvider>
    </QueryClientProvider>
  );
}

/** Sync direct streaming config — same logic as web DirectStreamingSync */
function DirectStreamingSync({ storage }: { storage: StorageAdapter }) {
  const client = useJellyfinClient();
  const qc = useQueryClient();
  const token = storage.getItem("tentacle_token");
  const { data, isFetched } = useStreamingConfig(token);

  useEffect(() => {
    if (data?.enabled && data.mediaBaseUrl && data.jellyfinToken) {
      client.setDirectStreaming({
        enabled: true,
        mediaBaseUrl: data.mediaBaseUrl,
        jellyfinToken: data.jellyfinToken,
      });
    } else {
      client.setDirectStreaming(null);
    }
    // Préchauffage de la mesure de débit (miroir TV/web) : la PREMIÈRE lecture
    // après le lancement peut déjà être capée — cache 10 min, fire-and-forget.
    // Sur la voie que prendront les segments, une fois la config CONNUE : une
    // mesure du proxy prise avant ne dirait rien du direct (et coûterait 6 Mo).
    // Remesurée quand la voie change — direct ouvert, ou coupé (hors du réseau
    // local) ; une voie inchangée garde sa mesure.
    if (token && isFetched) primeBitrateMeasure(client, MOBILE_BITRATE_MEASURE);
  }, [client, data, token, isFetched]);

  useEffect(() => {
    client.setOnDirectStreamingFail(() => {
      qc.invalidateQueries({ queryKey: [STREAMING_CONFIG_QUERY_KEY] });
    });
  }, [client, qc]);

  return null;
}
