import { useEffect } from "react";
import { AppState } from "react-native";
import { reportNetworkChanged, type JellyfinClient } from "@tentacle-tv/api-client";
import { getConnectivitySnapshot, subscribeConnectivity } from "@/offline/connectivityStore";
import { checkSession, setAppActive } from "./engineSession";

/**
 * Garde la session en vie. Le moteur tranche (`session/validate`) : il demande un verdict au serveur, se
 * reconnecte par les identifiants gardés s'il le peut, et ne ferme que sur deux refus. L'app ne fait que
 * lui dire QUAND regarder : des 401 d'affilée vus par le client TypeScript, le retour au premier plan, un
 * réseau qui change (l'adresse de Jellyfin à la maison ne répond plus dehors : la route se revoit).
 * Ce qui en sort arrive par `appSession` : un jeton neuf, une fin (`AuthRedirect` mène à la connexion),
 * un profil fermé (« Qui regarde ? »).
 */
export function useSessionWatch(client: JellyfinClient): void {
  useEffect(() => {
    client.setOnAuthExpired(async () => {
      if ((await checkSession(false)) === "ok") client.resetAuthState();
    });
  }, [client]);

  useEffect(() => {
    // Lancée en arrière-plan (une notification) : le moteur se tait jusqu'à ce qu'on la voie.
    if (AppState.currentState === "background") void setAppActive(false);
    const subscription = AppState.addEventListener("change", (state) => {
      // `inactive` (centre de notifications, appel) n'est pas « derrière » : rien ne s'arrête.
      if (state === "background") void setAppActive(false);
      if (state !== "active") return;
      void setAppActive(true).then(async () => {
        if ((await checkSession(true)) === "ok") client.resetAuthState();
      });
    });
    return () => subscription.remove();
  }, [client]);

  useEffect(() => {
    let seen = getConnectivitySnapshot().networkType;
    return subscribeConnectivity(() => {
      const { networkType } = getConnectivitySnapshot();
      if (networkType === seen) return;
      const known = seen !== "unknown";
      seen = networkType;
      // Le premier réseau connu n'est pas un changement ; sans réseau, il n'y a rien à sonder.
      if (known && networkType !== "none") reportNetworkChanged();
    });
  }, []);
}
