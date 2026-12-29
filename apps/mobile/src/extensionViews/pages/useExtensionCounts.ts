/**
 * LES COMPTEURS de l'onglet des extensions (« 3 » demandes en cours) : le moteur les réunit et dit quand les redemander. App
 * derrière, ou sans extension, aucune requête ne part. Un geste abouti chez une extension les périme de lui-même.
 */
import { useEffect } from "react";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { ExtensionCounts } from "@tentacle-tv/core/generated/ExtensionCounts";
import { useAppInFront } from "@/core/appInFront";
import { useViewLanguage } from "../view/client";
import { useExtensionList } from "./useExtensionList";

const NONE: ExtensionCounts = { total: 0, byPlugin: {}, againMs: null };

export function useExtensionCounts(): ExtensionCounts {
  const { list } = useExtensionList();
  const lang = useViewLanguage();
  const front = useAppInFront();
  const { data = NONE, reload } = useCoreQuery(list.pages.some(({ view }) => view !== null) ? { domain: "extensions", type: "extensionCounts", lang } : null);
  const { againMs } = data;
  useEffect(() => {
    if (againMs === null || !front) return undefined;
    const timer = setInterval(() => void reload(), againMs);
    return () => clearInterval(timer);
    // `reload` naît à chaque rendu, et fait toujours la même chose.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [againMs, front]);
  return data;
}
