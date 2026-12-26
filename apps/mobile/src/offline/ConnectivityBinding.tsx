import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { onSocketStatus } from "@tentacle-tv/api-client";
import { reportPossibleOutage, startConnectivityListeners } from "./connectivityStore";

/** Une requête applicative a-t-elle échoué « façon réseau » (coupure, délai, 5xx) ? */
function looksLikeOutage(error: unknown): boolean {
  if (error instanceof Error) {
    if (error.message === "Network request failed" || error.message === "RequestTimeout") return true;
  }
  const status = (error as { status?: unknown } | null)?.status;
  return typeof status === "number" && status >= 500;
}

/**
 * Ce que l'app voit et que le moteur ne peut pas voir : le réseau du téléphone, les requêtes et mutations du client
 * TypeScript qui échouent, sa socket qui tombe (le serveur redémarre, peut-être pour migrer sa base). Chacun se dit au
 * sondeur, qui décide. Ne rend rien ; nécessite AppProviders.
 */
export function ConnectivityBinding() {
  const queryClient = useQueryClient();

  useEffect(() => startConnectivityListeners(), []);

  useEffect(() => onSocketStatus((status) => {
    if (status === "closed") reportPossibleOutage();
  }), []);

  useEffect(() => {
    const unsubscribeQueries = queryClient.getQueryCache().subscribe((event) => {
      if (event.type === "updated" && event.action.type === "error" && looksLikeOutage(event.action.error)) {
        reportPossibleOutage();
      }
    });
    const unsubscribeMutations = queryClient.getMutationCache().subscribe((event) => {
      if (event.type === "updated" && event.action.type === "error" && looksLikeOutage(event.action.error)) {
        reportPossibleOutage();
      }
    });
    return () => {
      unsubscribeQueries();
      unsubscribeMutations();
    };
  }, [queryClient]);

  return null;
}
