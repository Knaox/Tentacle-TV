import {
  rehydratePlaybackSettings, rehydrateStillWatching, resetSocketSession, resetStillWatchingSession, setPreferencesToken,
} from "@tentacle-tv/api-client";
import type { UnpairContext } from "./unpair";

/** Ce que la MÉMOIRE garde du compte ouvert : quitter un profil (Famille) ou un compte Jellyfin en direct l'oublie. */
export function forgetSessionMemory({ jfClient, queryClient }: Pick<UnpairContext, "jfClient" | "queryClient">): void {
  jfClient.setAccessToken(null);
  jfClient.setDirectStreaming(null);
  jfClient.adoptJellyfinDeviceId(null);
  jfClient.resetAuthState();
  setPreferencesToken(null);
  queryClient.clear();
  resetSocketSession();
}

/** Le stockage du compte vidé, ses réglages relisent leur cache ; le temps regardé sans geste était le sien. */
export function rereadSessionSettings(): void {
  rehydratePlaybackSettings();
  rehydrateStillWatching();
  resetStillWatchingSession();
}
