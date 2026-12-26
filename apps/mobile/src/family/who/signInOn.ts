/** En direct, un compte déconnecté d'ici a été choisi : sa connexion, sur l'adresse exacte de son Jellyfin. */
import { setJellyfinTarget } from "@/auth/entry/jellyfinTarget";
import { askSession } from "@/session/engineSession";
import { getAppSession } from "@/session/appSession";

export function signInOn(serverUrl: string, _name: string): void {
  setJellyfinTarget({ baseUrl: serverUrl, name: null, version: null });
  // Le compte ouvert se quitte d'abord — sa tuile et son jeton restent — : tant qu'il l'est, la connexion ramène à l'accueil.
  if (getAppSession().mode !== null) void askSession({ domain: "accounts", type: "directLeave" });
}
