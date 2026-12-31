/**
 * LES EXTENSIONS DU COMPTE, telles que le moteur les dit : celles que l'app dessine et celles qui n'ont qu'une page web, leurs
 * rubriques, l'onglet. La même réponse pour la barre, un lien, une notification, une fiche. Ce qui s'en déduit pour une page
 * (`surfaceOf`) est une règle pure : `pageSurface.ts`.
 */
import { useEffect, useMemo, useState } from "react";
import { useCoreDoorState, useCoreFeatures, useCoreQuery } from "@tentacle-tv/api-client";
import { whenCoreLaunched } from "@/core/coreLaunch";
import { useViewLanguage } from "../view/client";
import { knownList, type KnownExtensions } from "./pageSurface";

/** La question posée au moteur : la même pour tous ceux qui la posent. */
export const listIntent = (lang: string) => ({ domain: "extensions", type: "extensionList", lang }) as const;

export function useExtensionList(): KnownExtensions {
  const lang = useViewLanguage();
  const { status } = useCoreDoorState();
  // Le serveur a répondu à « que sais-tu faire ? », ou n'a pas pu : la liste dira lequel des deux (vide, ou refusée).
  const { settled } = useCoreFeatures();
  const fresh = useCoreQuery(status === "ready" && settled ? listIntent(lang) : null);
  // En attendant : ce que l'appareil a gardé.
  const kept = useCoreQuery(status === "ready" && !fresh.data ? { domain: "extensions", type: "extensionListKept", lang } : null);
  const noEngine = useNoEngine(status);
  const refused = fresh.status === "refused" ? fresh.code : null;
  return useMemo(() => knownList({ noEngine, fresh: fresh.data, refused, kept: kept.data }), [noEngine, fresh.data, refused, kept.data]);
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
