import { useCallback } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { useJellyfinClient, useTentacleConfig } from "@tentacle-tv/api-client";
import { forgetDirectAccounts, holdsDirectAccounts } from "../auth/directEnd";
import { unpairDevice, type UnpairOrigin } from "../auth/unpair";

/** `unpairDevice` depuis un composant : le contexte (client Jellyfin, stockage,
 *  cache des requêtes) est celui de l'arbre. Sans serveur Tentacle, le moteur
 *  oublie d'abord ses comptes (jetons révoqués chez Jellyfin) — borné. */
export function useUnpairDevice(): (origin: UnpairOrigin) => void {
  const { storage } = useTentacleConfig();
  const queryClient = useQueryClient();
  const jfClient = useJellyfinClient();
  return useCallback(
    (origin: UnpairOrigin) => {
      const unpair = () => unpairDevice({ jfClient, storage, queryClient }, origin);
      if (holdsDirectAccounts(storage)) void forgetDirectAccounts().finally(unpair);
      else unpair();
    },
    [jfClient, storage, queryClient],
  );
}
