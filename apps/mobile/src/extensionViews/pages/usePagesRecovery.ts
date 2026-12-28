/**
 * LE SERVEUR REVIENT : ses pages d'extension viennent seules, sans relancer l'app. Monté une fois, par la coquille. Rien ne part
 * quand tout est su, hors ligne (le retour en ligne relance l'essai), ni app derrière.
 */
import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { useCoreFeature } from "@tentacle-tv/api-client";
import { useAppInFront } from "@/core/appInFront";
import { useActivePlugins } from "@/hooks/useActivePlugins";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { AGAIN_MS, RETRY_MS } from "../view/patience";
import { useViewLanguage } from "../view/client";
import { askPagesAgain } from "./askPagesAgain";
import { useNativePages } from "./useNativePages";

export function usePagesRecovery(): void {
  const client = useQueryClient();
  const lang = useViewLanguage();
  const front = useAppInFront();
  const offline = useOfflineMode();
  const { trouble } = useNativePages();
  const { isError } = useActivePlugins();
  // Il vient de dire qu'il les relaie : l'essai suivant part tout de suite.
  const served = useCoreFeature("extensions.views");
  const missing = (trouble !== null || isError) && front && !offline;
  useEffect(() => {
    if (!missing) return undefined;
    let gone = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const next = (tries: number): void => {
      timer = setTimeout(() => { void askPagesAgain(client, lang).then((heard) => { if (!gone && !heard) next(tries + 1); }); }, RETRY_MS[tries] ?? AGAIN_MS);
    };
    next(0);
    return () => { gone = true; clearTimeout(timer); };
  }, [missing, served, client, lang]);
}
