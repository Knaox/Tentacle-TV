import React, { useEffect, useLayoutEffect, useMemo, useRef } from "react";
import { AppState } from "react-native";
import { QueryClientProvider, focusManager, useQueryClient } from "@tanstack/react-query";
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
} from "@tentacle-tv/api-client";
import { i18n } from "@tentacle-tv/shared";
import AsyncStorage from "@react-native-async-storage/async-storage";
import { MOBILE_CLIENT_NAME, MOBILE_DEVICE_NAME, MOBILE_VERSION } from "@/core/deviceIdentity";
import { useSessionWatch } from "@/session/useSessionWatch";
import { useAppSession, useSessionEpoch } from "@/session/useAppSession";
import "@/session/sessionCache";
import { queryClient } from "./queryClient";
import type { StorageAdapter, UuidGenerator } from "@tentacle-tv/api-client";
import { ThemeProvider } from "@/theme";
import { PushRegistrationSync } from "@/hooks/usePushRegistration";
import { TranscodeCleanupSync } from "@/providers/TranscodeCleanupSync";
import { SessionChannelSync } from "@/session/SessionChannelSync";
import { StorageReadyContext } from "./StorageReadyContext";
import { MOBILE_BITRATE_MEASURE } from "@/utils/bitrateMeasureOptions";

interface AppProvidersProps {
  storage: StorageAdapter;
  uuid: UuidGenerator;
  /** Vrai une fois `storage.hydrate()` terminé. */
  storageReady: boolean;
  children: React.ReactNode;
}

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

export function AppProviders({ storage, uuid, storageReady, children }: AppProvidersProps) {
  // La session que le moteur tient (`session/appSession.ts`). Chaque changement — connexion, profil,
  // serveur, jeton neuf — fait avancer l'époque : le client renaît, comme le rechargement de page du bureau.
  const session = useAppSession();
  const sessionEpoch = useSessionEpoch();
  const { serverUrl, jellyfinUrl, token } = session;
  const client = useMemo(() => {
    const jellyfinBase = jellyfinUrl ?? (serverUrl ? `${serverUrl}/api/jellyfin` : "");
    // L'identité annoncée à Jellyfin : la même que celle du moteur (`core/deviceIdentity.ts`).
    const c = new JellyfinClient(jellyfinBase, storage, uuid, MOBILE_DEVICE_NAME, MOBILE_CLIENT_NAME, MOBILE_VERSION);
    // Jellyfin 12 nomme pistes et libellés dans la langue de l'interface (Accept-Language).
    c.followLanguage(i18n);
    c.setAccessToken(token);
    // En direct, le jeton est lié à l'identité que le moteur a présentée en se connectant.
    if (session.deviceId) c.adoptJellyfinDeviceId(session.deviceId);
    return c;
  // `storageReady` : le premier rendu lit un cache encore vide — l'identité d'appareil se relit ensuite.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sessionEpoch, storageReady]);

  // « Vous regardez encore ? » : si son magasin est né avant la relecture du stockage, sa copie locale
  // (le réglage, la preuve que le serveur le connaît) vaut pour le hors ligne.
  useEffect(() => {
    if (storageReady) rehydrateStillWatching();
  }, [storageReady]);

  // Le moteur garde la session en vie ; l'app lui dit quand regarder.
  useSessionWatch(client);

  // Les adresses et le jeton AVANT les requêtes des enfants : leurs effets
  // passent avant ceux du parent, mais après TOUS les effets de mise en page.
  // Posées dans un `useEffect`, la config du direct partait sans hôte au
  // démarrage à froid (« /api/config/streaming » relatif, échec sans
  // nouvel essai) — et tout passait par le proxy jusqu'au retour au premier plan.
  useLayoutEffect(() => {
    // Sans serveur, l'adresse d'avant reste : plus aucun jeton ne l'accompagne, et en direct rien ne
    // lui parle (`functionHere`).
    if (serverUrl) {
      setPreferencesBackendUrl(serverUrl);
      setConfigBackendUrl(serverUrl);
      setStreamingConfigBackendUrl(serverUrl);
      setNotificationsBackendUrl(serverUrl);
      setPushBackendUrl(serverUrl);
      setTicketsBackendUrl(serverUrl);
      setPairingBackendUrl(serverUrl);
      setShareLinkBackendUrl(serverUrl);
      setWsBackendUrl(serverUrl);
    }
    const tentacleToken = session.mode === "server" ? token : null;
    setPreferencesToken(tentacleToken);
    setShareLinkToken(tentacleToken);
    setPairingToken(tentacleToken);
    setPushToken(tentacleToken);
  }, [serverUrl, token, session.mode]);

  // Après un changement de compte, app ouverte : ses réglages (lecture, « Vous regardez encore ? »)
  // sont ceux du NOUVEAU, relus aussitôt — jamais ceux du précédent gardés en cache.
  const { userId } = session;
  const shownUser = useRef<string | null>(null);
  useEffect(() => {
    if (!storageReady) return;
    const changed = shownUser.current !== null && userId !== null && shownUser.current !== userId;
    shownUser.current = userId ?? shownUser.current;
    if (!changed) return;
    resyncPlaybackSettings();
    resyncStillWatching();
  }, [userId, storageReady]);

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
            <SessionChannelSync token={storageReady && serverUrl ? token : null} />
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
