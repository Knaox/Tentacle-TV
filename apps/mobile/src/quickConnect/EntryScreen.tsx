import { useState, useSyncExternalStore } from "react";
import { getJellyfinTarget, subscribeJellyfinTarget } from "@/auth/entry/jellyfinTarget";
import { JellyfinCodeScreen } from "./JellyfinCodeScreen";
import { JoinScreen } from "./JoinScreen";
import { linkWaits } from "./pendingLink";

/** La connexion rapide avant toute session : celle d'un serveur Tentacle, ou de Jellyfin choisi en direct. */
export function EntryScreen() {
  const jellyfin = useSyncExternalStore(subscribeJellyfinTarget, getJellyfinTarget, getJellyfinTarget);
  // Un QR code visé par le système porte SON serveur : il l'emporte sur le Jellyfin choisi avant.
  const [linked] = useState(linkWaits);
  // Le choix de l'arrivée tient : rejoindre un serveur oublie ce Jellyfin, la page ne change pas pour autant.
  const [target] = useState(jellyfin);
  return target && !linked ? <JellyfinCodeScreen target={target} /> : <JoinScreen />;
}
