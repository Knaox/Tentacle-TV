import React from "react";
import { AppState } from "react-native";
import { QueryClientProvider, focusManager } from "@tanstack/react-query";
import type { StorageAdapter } from "@tentacle-tv/api-client";
import { PushRegistrationSync } from "@/hooks/usePushRegistration";
import { TranscodeCleanupSync } from "@/providers/TranscodeCleanupSync";
import "@/session/sessionCache";
import { useAppSession } from "@/session/useAppSession";
import { useSessionWatch } from "@/session/useSessionWatch";
import { ThemeProvider } from "@/theme";
import { AppStorageContext } from "./AppStorageContext";
import { StorageReadyContext } from "./StorageReadyContext";
import { queryClient } from "./queryClient";

// Refetch les queries stale quand l'app revient au premier plan
focusManager.setEventListener((handleFocus) => {
  const sub = AppState.addEventListener("change", (state) => {
    handleFocus(state === "active");
  });
  return () => sub.remove();
});

interface AppProvidersProps {
  storage: StorageAdapter;
  /** Vrai une fois `storage.hydrate()` terminé. */
  storageReady: boolean;
  children: React.ReactNode;
}

/** Ce que toute l'app partage. Le réseau, le canal du serveur, la session : au moteur ; ici, rien ne parle à un serveur. */
export function AppProviders({ storage, storageReady, children }: AppProvidersProps) {
  // La session que le moteur tient (`session/appSession.ts`).
  const { serverUrl } = useAppSession();
  // Le moteur garde la session en vie ; l'app lui dit quand regarder.
  useSessionWatch();

  return (
    <QueryClientProvider client={queryClient}>
      <ThemeProvider>
        <AppStorageContext.Provider value={storage}>
          <StorageReadyContext.Provider value={storageReady}>
            <PushRegistrationSync storage={storage} serverUrl={serverUrl} />
            <TranscodeCleanupSync />
            {children}
          </StorageReadyContext.Provider>
        </AppStorageContext.Provider>
      </ThemeProvider>
    </QueryClientProvider>
  );
}
