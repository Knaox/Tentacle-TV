/**
 * CE QUE REACT QUERY LIT D'UNE INTENTION : sa clé mise à part, tout vient du tableau du moteur.
 *
 * L'app TV est encore sur React Query v4, le mobile sur la v5. Les mêmes crochets servent aux deux : les quelques options
 * qui n'y ont ni le même nom ni le même sens se traduisent ICI, et nulle part ailleurs. Quand la TV passera à la v5, la
 * moitié v4 de ce fichier s'en va seule. Les essais des crochets se rejouent sur les deux versions (`vitest.config.ts`).
 */
import type { QueryClient } from "@tanstack/react-query";
import type { CoreData } from "./coreData";
import type { AnyIntent } from "./coreKey";
import { codeOf, RATE_LIMITED } from "./askOrRefuse";

/** Le serveur demande d'attendre : on repose la question à ce pas. Le moteur ne l'envoie qu'une fois la voie libre. */
const RATE_LIMITED_RETRY_MS = 10_000;

/** La question repart d'elle-même quand le serveur a demandé d'attendre. v5 : `(query)` ; v4 : `(data, query)`. */
function patience(...args: unknown[]): number | false {
  const query = args[args.length - 1] as { state: { error: unknown } };
  return codeOf(query.state.error) === RATE_LIMITED ? RATE_LIMITED_RETRY_MS : false;
}

/** `getLogger` n'existe que dans la v4. */
const isV4 = (client: QueryClient): boolean => "getLogger" in client;

export interface ReadOptions {
  enabled: boolean;
  /** v5 : un écran recouvert n'écoute plus. La v4 l'ignore : il y est éteint (`enabled`), ce qui revient au même. */
  subscribed?: boolean;
  staleTime: number | (() => number);
  gcTime: number;
  retry: false;
  refetchInterval: (...args: unknown[]) => number | false;
}

/** `asking` : l'écran a une question à poser. `active` : il est devant. */
export function readOptions(client: QueryClient, data: CoreData, intent: AnyIntent | null, { asking, active }: { asking: boolean; active: boolean }): ReadOptions {
  const fresh = (): number => (intent ? (data.table().policyOf(intent).freshMs ?? Number.POSITIVE_INFINITY) : 0);
  const gcTime = data.table().keepMs;
  // Le moteur a déjà ses reprises (`net/retry.rs`).
  const common = { gcTime, retry: false as const, refetchInterval: patience };
  if (isV4(client)) return { ...common, enabled: asking && active, staleTime: fresh(), ...{ cacheTime: gcTime } };
  // Une FONCTION : le tableau peut arriver après la première image.
  return { ...common, enabled: asking, subscribed: active, staleTime: fresh };
}
