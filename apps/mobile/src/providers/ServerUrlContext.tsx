import { createContext, useContext } from "react";

export interface ServerUrlContextValue {
  /** Le serveur Tentacle réglé ; `null` sans serveur, ou en connexion directe à un Jellyfin. */
  serverUrl: string | null;
}

export const ServerUrlContext = createContext<ServerUrlContextValue>({ serverUrl: null });

export function useServerUrl() {
  return useContext(ServerUrlContext);
}
