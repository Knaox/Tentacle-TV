/**
 * LES COMPTEURS des pages d'extension (« 3 » demandes en cours), au bout de leur ligne : relus chaque minute tant que l'app
 * est devant, et tout de suite après un geste abouti. Sans extension qui en déclare un, aucune requête ne part.
 */
import { useEffect, useMemo } from "react";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { useAppInFront } from "@/core/appInFront";
import { useViewLanguage } from "../view/client";
import { onBadgesChanged } from "./badgeNews";
import { useNativePages } from "./useNativePages";

const EVERY = 60_000;

export function useNavBadges(): Readonly<Record<string, string>> {
  const { pages } = useNativePages();
  const lang = useViewLanguage();
  const front = useAppInFront();
  const any = pages.length > 0;
  const { data, reload } = useCoreQuery(any ? { domain: "extensions", type: "viewBadges", lang } : null);
  useEffect(() => {
    if (!any || !front) return undefined;
    const timer = setInterval(() => void reload(), EVERY);
    const off = onBadgesChanged(() => void reload());
    return () => { clearInterval(timer); off(); };
    // `reload` naît à chaque rendu, et fait toujours la même chose.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [any, front]);
  return useMemo(() => Object.fromEntries((data ?? []).map(({ nav, badge }) => [nav, badge.label])), [data]);
}
