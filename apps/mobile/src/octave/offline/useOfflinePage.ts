/**
 * Octave (mobile) — ce qu'une page du serveur MONTRE : jamais une page vide, jamais une erreur pour ce qu'on a déjà, jamais une
 * attente sans fin sans réseau. Le moteur rend la page gardée quand il l'a (`freshness/pages.rs`) ; s'il la refuse hors ligne, la
 * collection GARDÉE la remplace si elle existe (`candidates` : ses clés possibles), sinon « Pas disponible hors ligne », jamais un
 * « Réessayer » qui ne peut qu'échouer. Hors de la portée du hors ligne (un profil) : aucune collection.
 */
import { useSyncExternalStore } from "react";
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
  // Hors ligne, la page gardée arrive du moteur en quelques millisecondes : la question est encore en route, on l'attend.
  const asking = query.isPending && !query.isError;
  if (query.data != null) return { view: "content", keptKey };
  if (asking) return { view: "loading", keptKey };
  if (offline) return { view: keptKey ? "kept" : "offlineMissing", keptKey };
  return { view: "error", keptKey };
}
