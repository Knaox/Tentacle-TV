/**
 * Octave mobile — la musique EN DIRECT, une fois par coquille. Le moteur tient le canal du serveur et dit ce qui a changé
 * (`freshness/stale`, `octave.favoritesChanged`) ; ses propres réponses (`useCoreQuery`) se relisent d'elles-mêmes. Ici, les pages
 * encore lues en TypeScript suivent (`musicNews.ts`) : une playlist ou un like changé au bureau se voit, et inversement, jamais
 * un relevé. La file, le titre en cours et la tenue à jour du hors ligne sont au moteur aussi. Ne rend rien.
 */

import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";
import {
  patchFavorites, refreshIdleOrderPage, setClientFetchAnnounced, useCoreEvent, useMusicCapability, useServerCapability, withFavorites, type OrderPage,
} from "@tentacle-tv/api-client";
import { clearHeart } from "../gestures/hearts";
import { rereadsOf } from "./musicNews";

export function OctaveEventsHost() {
  const qc = useQueryClient();
  const capable = useMusicCapability();
  useCoreEvent("freshness", "stale", (news) => {
    const { keys, pages } = rereadsOf(news);
    for (const key of keys) void qc.invalidateQueries({ queryKey: key });
    for (const page of pages) refreshIdleOrderPage(qc, page as OrderPage);
  });
  // Un cœur changé ailleurs se pose partout où il se voit, sans rien relire : sur l'ancien cache comme sur les réponses du moteur.
  useCoreEvent("octave", "favoritesChanged", ({ changes }) => {
    const hearts = new Map(changes.map(({ jellyfinId, favorite }) => [jellyfinId, favorite]));
    patchFavorites(qc, hearts);
    qc.setQueriesData({ predicate: ({ queryKey }) => queryKey[0] === "core" && (queryKey[1] as { domain?: string } | null)?.domain === "octave" }, (data: unknown) => withFavorites(data, hearts));
    for (const { jellyfinId } of changes) clearHeart(`jf:${jellyfinId}`);
  });
  // Les requêtes que l'extension confie à CE téléphone, c'est le moteur qui les exécute ; ce qui lui parle encore d'ici se dit
  // capable d'en recevoir la réponse.
  const delegates = useServerCapability("plugins.clientFetch") && capable;
  useEffect(() => {
    setClientFetchAnnounced(delegates);
    return () => setClientFetchAnnounced(false);
  }, [delegates]);
  return null;
}
