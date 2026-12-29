import React, { useEffect, useLayoutEffect, useMemo } from "react";
import { AppState } from "react-native";
import { QueryClientProvider, focusManager, useQueryClient } from "@tanstack/react-query";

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
  setConfigBackendUrl,
  setStreamingConfigBackendUrl,
  setWsBackendUrl,
} from "@tentacle-tv/api-client";
import { i18n } from "@tentacle-tv/shared";
import { MOBILE_CLIENT_NAME, MOBILE_DEVICE_NAME, MOBILE_VERSION } from "@/core/deviceIdentity";
import { useSessionWatch } from "@/session/useSessionWatch";
import { jellyfinBaseOf } from "@/session/appSession";
import { useAppSession, useSessionEpoch } from "@/session/useAppSession";
import "@/session/sessionCache";
import { queryClient } from "./queryClient";
import type { StorageAdapter, UuidGenerator } from "@tentacle-tv/api-client";
import { ThemeProvider } from "@/theme";
import { PushRegistrationSync } from "@/hooks/usePushRegistration";
import { TranscodeCleanupSync } from "@/providers/TranscodeCleanupSync";
import { SessionChannelSync } from "@/session/SessionChannelSync";
import { StorageReadyContext } from "./StorageReadyContext";
import { AppStorageContext } from "./AppStorageContext";

interface AppProvidersProps {
  storage: StorageAdapter;
  uuid: UuidGenerator;
  /** Vrai une fois `storage.hydrate()` terminé. */
  storageReady: boolean;
  children: React.ReactNode;
}

export function AppProviders({ storage, uuid, storageReady, children }: AppProvidersProps) {
  // La session que le moteur tient (`session/appSession.ts`). Chaque changement — connexion, profil,
  // serveur, jeton neuf — fait avancer l'époque : le client renaît, comme le rechargement de page du bureau.
  const session = useAppSession();
  const sessionEpoch = useSessionEpoch();
  const { serverUrl, token } = session;
  const client = useMemo(() => {
    // L'identité annoncée à Jellyfin : la même que celle du moteur (`core/deviceIdentity.ts`).
    const c = new JellyfinClient(jellyfinBaseOf(session), storage, uuid, MOBILE_DEVICE_NAME, MOBILE_CLIENT_NAME, MOBILE_VERSION);
    // Jellyfin 12 nomme pistes et libellés dans la langue de l'interface (Accept-Language).
    c.followLanguage(i18n);
    c.setAccessToken(token);
    // En direct, le jeton est lié à l'identité que le moteur a présentée en se connectant.
    if (session.deviceId) c.adoptJellyfinDeviceId(session.deviceId);
    return c;
  // `storageReady` : le premier rendu lit un cache encore vide — l'identité d'appareil se relit ensuite.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sessionEpoch, storageReady]);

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
      setWsBackendUrl(serverUrl);
    }
    setPreferencesToken(session.mode === "server" ? token : null);
  }, [serverUrl, token, session.mode]);

  const configValue = useMemo(
    () => ({ storage, uuid }),
    [storage, uuid],
  );

  return (
    <QueryClientProvider client={queryClient}>
      <ThemeProvider>
        <TentacleConfigContext.Provider value={configValue}>
          <AppStorageContext.Provider value={storage}>
          <StorageReadyContext.Provider value={storageReady}>
          <JellyfinClientContext.Provider value={client}>
            <DirectStreamingSync storage={storage} />
            <SessionChannelSync token={storageReady && serverUrl ? token : null} />
            <PushRegistrationSync storage={storage} serverUrl={serverUrl} />
            <TranscodeCleanupSync />
            {children}
          </JellyfinClientContext.Provider>
          </StorageReadyContext.Provider>
          </AppStorageContext.Provider>
        </TentacleConfigContext.Provider>
      </ThemeProvider>
    </QueryClientProvider>
  );
}

/**
 * Sync direct streaming config — same logic as web DirectStreamingSync. Sans la mesure de débit du web : au mobile, c'est le
 * moteur qui mène la lecture et mesure, au moment de lire ; ici, elle rapatriait 3 Mo à chaque ouverture pour personne.
 */
function DirectStreamingSync({ storage }: { storage: StorageAdapter }) {
  const client = useJellyfinClient();
  const qc = useQueryClient();
  const token = storage.getItem("tentacle_token");
  const { data } = useStreamingConfig(token);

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
  }, [client, data]);

  useEffect(() => {
    client.setOnDirectStreamingFail(() => {
      qc.invalidateQueries({ queryKey: [STREAMING_CONFIG_QUERY_KEY] });
    });
  }, [client, qc]);

  return null;
}
