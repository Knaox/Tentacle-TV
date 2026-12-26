import { useSyncExternalStore } from "react";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { getJellyfinTarget, subscribeJellyfinTarget } from "../entry/jellyfinTarget";
import { JellyfinLogin } from "./JellyfinLogin";
import { TentacleLogin } from "./TentacleLogin";

/** La connexion : par le serveur Tentacle réglé, ou en direct au Jellyfin choisi à l'écran du serveur. */
export function LoginScreen() {
  const { serverUrl } = useServerUrl();
  const jellyfin = useSyncExternalStore(subscribeJellyfinTarget, getJellyfinTarget, getJellyfinTarget);
  if (jellyfin) return <JellyfinLogin key={jellyfin.baseUrl} target={jellyfin} />;
  return serverUrl ? <TentacleLogin serverUrl={serverUrl} /> : null;
}
