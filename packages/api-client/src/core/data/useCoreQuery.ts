/**
 * DEMANDER une réponse au moteur, depuis un écran.
 *
 *   const fiche = useCoreQuery({ domain: "library", type: "ficheView", itemId });
 *   if (fiche.status === "loading") return <Silhouette />;
 *
 * L'écran ne dit ni combien de temps la réponse vaut, ni ce qui la périme : le moteur le sait (`coreData.ts`).
 * Une demande par écran ou par rangée, jamais par ligne ni par rendu : la porte est asynchrone.
 */
import { useCallback } from "react";
import type { AnswerOf, Intent } from "@tentacle-tv/core";
import { useQuery, useQueryClient, type QueryClient, type UseQueryResult } from "@tanstack/react-query";
import { askOrRefuse, codeOf, RATE_LIMITED } from "./askOrRefuse";
import { attachCoreData, readOptions, type CoreData } from "./coreData";
import { coreKey } from "./coreKey";
import { useCoreScreenActive } from "./coreScreenActive";

/** Le serveur demande d'attendre : on repose la question à ce pas. Le moteur ne l'envoie qu'une fois la voie libre. */
const RATE_LIMITED_RETRY_MS = 10_000;

export type CoreQueryStatus = "loading" | "ready" | "refused";

export interface CoreQueryBase {
  /** Le code du refus de la dernière demande, même quand une réponse connue reste montrée ; `null` : aucun. */
  code: string | null;
  /** Une relecture court derrière ce qui est montré. */
  refreshing: boolean;
  /** Redemande maintenant (tirer pour rafraîchir) ; résolue quand la réponse est là. */
  reload: () => Promise<void>;
}

/** `loading` : rien à montrer encore. `ready` : `data` est là. `refused` : rien à montrer, et `code` dit pourquoi. */
export type CoreQuery<T> = CoreQueryBase &
  ({ status: "ready"; data: T } | { status: "loading"; data: undefined } | { status: "refused"; data: undefined; code: string });

export interface CoreQueryOptions<Data, T> {
  /** Un morceau de la réponse : le composant ne se redessine que si ce morceau change. */
  select?: (data: Data) => T;
  /** Faux : ne rien demander pour l'instant (un volet fermé). */
  enabled?: boolean;
}

/** Demande ; au lancement, une réponse gardée étant montrée, attend d'abord que le serveur soit connu. */
export async function read<I extends Intent>(client: QueryClient, data: CoreData, intent: I): Promise<AnswerOf<I>> {
  await data.opened();
  const key = coreKey(intent);
  const heldOver = data.table().policyOf(intent).launch && client.getQueryData(key) !== undefined;
  if (heldOver) await data.serverKnown();
  data.asking(key);
  return askOrRefuse(intent);
}

/** La question repart d'elle-même quand le serveur a demandé d'attendre. */
export const patience = (query: { state: { error: unknown } }): number | false =>
  codeOf(query.state.error) === RATE_LIMITED ? RATE_LIMITED_RETRY_MS : false;

/** Ce qu'un écran lit d'une requête. */
export function told<T>(result: Pick<UseQueryResult<T>, "data" | "error" | "isFetching" | "refetch">): CoreQuery<T> {
  const code = codeOf(result.error);
  const { data } = result;
  const base = {
    code,
    refreshing: result.isFetching && data !== undefined,
    reload: () => result.refetch().then(() => undefined),
  };
  if (data !== undefined) return { ...base, status: "ready", data };
  if (code !== null && !result.isFetching) return { ...base, status: "refused", data: undefined, code };
  return { ...base, status: "loading", data: undefined };
}

/** `null` : rien à demander encore (un identifiant pas connu). */
export function useCoreQuery<const I extends Intent, T = AnswerOf<I>>(
  intent: I | null,
  options: CoreQueryOptions<AnswerOf<I>, T> = {},
): CoreQuery<T> {
  const client = useQueryClient();
  const data = attachCoreData(client);
  const active = useCoreScreenActive();
  const result = useQuery<AnswerOf<I>, Error, T>({
    queryKey: intent ? coreKey(intent) : ["core", null],
    queryFn: () => read(client, data, intent as I),
    enabled: intent !== null && options.enabled !== false,
    select: options.select,
    subscribed: active,
    refetchInterval: patience,
    ...readOptions(data, intent),
  });
  return told(result);
}

/**
 * Demander d'AVANCE ce que l'écran suivant demandera (un doigt posé, un onglet voisin). Rien si c'est frais. Rend la réponse,
 * pour qui a encore à préparer à partir d'elle ; `undefined` : refusée. Jamais une erreur.
 */
export function useCorePrefetch(): <const I extends Intent>(intent: I) => Promise<AnswerOf<I> | undefined> {
  const client = useQueryClient();
  return useCallback((intent) => prefetchCore(client, intent), [client]);
}

export async function prefetchCore<const I extends Intent>(client: QueryClient, intent: I): Promise<AnswerOf<I> | undefined> {
  const data = attachCoreData(client);
  const { staleTime, gcTime } = readOptions(data, intent);
  const queryKey = coreKey(intent);
  await client.prefetchQuery({ queryKey, queryFn: () => read(client, data, intent), staleTime: staleTime(), gcTime, retry: false });
  return client.getQueryData<AnswerOf<I>>(queryKey);
}
