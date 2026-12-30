import { useEffect, useState } from "react";
import { useMediaItem } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { SEARCH_TOP_SETTLE_MS } from "@tentacle-tv/tv-core";

/**
 * La fiche du meilleur résultat : son résumé et l'empreinte de son affiche, que
 * la réponse du moteur ne porte pas. Déjà lue par l'app, elle sert aussitôt ;
 * sinon elle ne se lit qu'une fois le même titre resté en tête un moment
 * (`SEARCH_TOP_SETTLE_MS`) : jamais une requête par frappe. C'est la clé de la
 * page de détail : OK sur la ligne l'ouvre d'autant plus vite.
 */
export function useTopFiche(topId: string | null): MediaItem | undefined {
  const [settled, setSettled] = useState<string | null>(null);
  useEffect(() => {
    if (!topId) return undefined;
    const timer = setTimeout(() => setSettled(topId), SEARCH_TOP_SETTLE_MS);
    return () => clearTimeout(timer);
  }, [topId]);
  const { data } = useMediaItem(topId ?? undefined, { enabled: topId !== null && settled === topId });
  return topId && data?.Id === topId ? data : undefined;
}
