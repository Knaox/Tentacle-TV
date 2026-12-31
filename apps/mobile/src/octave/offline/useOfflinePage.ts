/**
 * Octave (mobile) — ce qu'une page du serveur MONTRE : jamais une page vide, jamais une erreur pour ce qu'on a déjà, jamais une
 * attente sans fin sans réseau. Le moteur rend la page gardée quand il l'a (`freshness/pages.rs`) ; s'il la refuse hors ligne, la
 * collection GARDÉE la remplace si elle existe (`candidates` : ses clés possibles), sinon « Pas disponible hors ligne », jamais un
 * « Réessayer » qui ne peut qu'échouer. Hors de la portée du hors ligne (un profil) : aucune collection.
 */
import { useEffect, useState, useSyncExternalStore } from "react";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { keepsCollection, subscribeKeptMusic } from "./keptMusic";
import { useOfflineSurface } from "./musicOfflineContext";

export type PageView = "content" | "loading" | "error" | "kept" | "offlineMissing";

/** Les clés sous lesquelles une page est gardée en entier. */
export const LIKED_COLLECTION = "playlist:liked";
export const playlistCollection = (id: string): string => `playlist:jf:${id}`;

interface QueryLike {
  data?: unknown;
  isPending: boolean;
  isError: boolean;
}

export function useOfflinePage(query: QueryLike, candidates: readonly string[] = []): { view: PageView; keptKey: string | null } {
  const offline = useOfflineMode();
  const surface = useOfflineSurface();
  // Lu comme une chaîne : la page ne se redessine que si SA collection apparaît ou part.
  const read = () => (surface.visible ? (candidates.find(keepsCollection) ?? null) : null);
  const keptKey = useSyncExternalStore(subscribeKeptMusic, read, read);
  const asking = query.isPending && !query.isError;
  const waited = useWaited(offline && asking && query.data == null);
  if (query.data != null) return { view: "content", keptKey };
  if (offline) return { view: asking && !waited ? "loading" : keptKey ? "kept" : "offlineMissing", keptKey };
  return { view: asking ? "loading" : "error", keptKey };
}

/** Hors ligne, le moteur rend une page gardée en quelques millisecondes : au-delà, elle ne viendra pas. */
const KEPT_PAGE_MS = 500;

function useWaited(waiting: boolean): boolean {
  const [waited, setWaited] = useState(false);
  useEffect(() => {
    if (!waiting) return setWaited(false);
    const timer = setTimeout(() => setWaited(true), KEPT_PAGE_MS);
    return () => clearTimeout(timer);
  }, [waiting]);
  return waited;
}
