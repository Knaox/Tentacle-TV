/**
 * LES PAGES D'EXTENSION QUE L'APP DESSINE : celles que le moteur dit servies par une vue, pour ce compte et ce serveur. Ce qui
 * s'en déduit pour une page (`surfaceOf`) est une règle pure : `pageSurface.ts`.
 */
import { useEffect, useMemo, useState } from "react";
import { useCoreDoorState, useCoreFeatures, useCoreQuery } from "@tentacle-tv/api-client";
import { whenCoreLaunched } from "@/core/coreLaunch";
import { useViewLanguage } from "../view/client";
import { knownPages, type KnownPages } from "./pageSurface";

/** La question posée au moteur : la même pour tous ceux qui la posent. */
export const pagesIntent = (lang: string) => ({ domain: "extensions", type: "viewPages", lang, platform: "mobile" }) as const;

export function useNativePages(): KnownPages {
  const lang = useViewLanguage();
  const { status } = useCoreDoorState();
  // Le serveur a répondu à « que sais-tu faire ? », ou n'a pas pu : la liste dira lequel des deux (vide, ou refusée).
  const { settled } = useCoreFeatures();
  const fresh = useCoreQuery(status === "ready" && settled ? pagesIntent(lang) : null);
  // En attendant : celles que l'appareil a gardées.
  const kept = useCoreQuery(status === "ready" && !fresh.data ? { domain: "extensions", type: "viewPagesKept", lang, platform: "mobile" } : null);
  const noEngine = useNoEngine(status);
  const refused = fresh.status === "refused" ? fresh.code : null;
  return useMemo(() => knownPages({ noEngine, fresh: fresh.data, refused, kept: kept.data?.pages }), [noEngine, fresh.data, refused, kept.data]);
}

/** Avant son lancement, la porte dit déjà « pas de moteur » : une page ouverte par un lien l'entendrait. */
function useNoEngine(status: ReturnType<typeof useCoreDoorState>["status"]): boolean {
  const [launched, setLaunched] = useState(false);
  useEffect(() => {
    let gone = false;
    void whenCoreLaunched().then(() => { if (!gone) setLaunched(true); });
    return () => { gone = true; };
  }, []);
  return launched && (status === "absent" || status === "failed");
}
