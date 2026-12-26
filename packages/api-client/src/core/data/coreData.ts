/**
 * LE CACHE D'UNE APP, tenu par le moteur : ce fichier branche un `QueryClient` sur lui, une fois.
 *
 * - le tableau de fraîcheur est lu au démarrage (`freshness/table`) ;
 * - ce que le moteur a gardé du dernier lancement se montre tout de suite (`freshness/launch`) ;
 * - `freshness/stale` : ce qui est montré se relit, le reste à sa prochaine visite. Plusieurs annonces du même
 *   geste n'en font qu'une, et aucune relecture ne part tant qu'un geste court (elle montrerait l'état d'avant) ;
 * - `freshness/everything` : un autre compte ou un autre serveur, tout s'oublie.
 */
import type { CoreDoor, CoreEvent } from "@tentacle-tv/core";
import type { Query, QueryClient } from "@tanstack/react-query";
import { askCore } from "../askCore";
import { onCoreDoorReady } from "../coreDoorStore";
import { getCoreFeatures, subscribeCoreFeatures } from "../coreFeatures";
import { coreKey, intentOfKey, type AnyIntent } from "./coreKey";
import { indexTable, NO_TABLE, noNews, perishes, type FreshnessIndex, type StaleNews } from "./freshness";

/** Les annonces d'un même geste arrivent d'un trait : le temps de les réunir. */
export const NEWS_GATHER_MS = 50;

export interface CoreData {
  /** Le tableau du moteur ; l'ordinaire tant qu'il n'est pas lu. */
  table(): FreshnessIndex;
  /** Un geste part, puis finit : rien ne se relit entre les deux. */
  gestureStarted(): void;
  gestureEnded(): void;
  gesturesRunning(): number;
  /** Attend, au lancement, que le serveur ait dit ce qu'il sait faire. */
  serverKnown(): Promise<void>;
}

const attached = new WeakMap<QueryClient, CoreData>();
const isCore = (query: Query): boolean => intentOfKey(query.queryKey) !== null;

function createCoreData(client: QueryClient): CoreData {
  let index = NO_TABLE;
  let news: StaleNews = noNews();
  let gathering: ReturnType<typeof setTimeout> | null = null;
  let gestures = 0;

  const flush = (): void => {
    gathering = null;
    if (gestures > 0) return; // `gestureEnded` y revient
    const current = news;
    news = noNews();
    if (current.about.size === 0 && !current.titlesMoved) return;
    void client.invalidateQueries({
      predicate: (query) => {
        const intent = intentOfKey(query.queryKey);
        return intent !== null && perishes(index.policyOf(intent), query.state.data, current);
      },
    });
  };
  const gather = (): void => {
    gathering ??= setTimeout(flush, NEWS_GATHER_MS);
  };

  const showLastLaunch = async (door: CoreDoor): Promise<void> => {
    const kept = await askCore(door, { domain: "freshness", type: "launch" });
    if (!kept.ok) return;
    for (const { intent, data, savedAtMs } of kept.data) {
      const key = coreKey(intent as AnyIntent);
      // Une réponse arrivée entre-temps est plus neuve.
      if (client.getQueryData(key) === undefined) client.setQueryData(key, data, { updatedAt: savedAtMs });
    }
  };

  const forget = (door: CoreDoor): void => {
    news = noNews();
    client.removeQueries({ predicate: (query) => isCore(query) && !query.isActive() });
    void client.resetQueries({ predicate: isCore });
    void showLastLaunch(door);
  };

  const follow = (door: CoreDoor, event: CoreEvent): void => {
    if (event.domain !== "freshness") return;
    if (event.type === "everything") {
      if (event.forget) forget(door);
      else void client.invalidateQueries({ predicate: isCore });
      return;
    }
    for (const subject of event.about) news.about.add(subject);
    if (event.titles) {
      news.titlesMoved = true;
      for (const id of event.titles) news.titles.add(id);
    }
    gather();
  };

  onCoreDoorReady((door) => {
    door.subscribe((event) => follow(door, event));
    void askCore(door, { domain: "freshness", type: "table" }).then((table) => {
      if (table.ok) index = indexTable(table.data);
    });
    void showLastLaunch(door);
  });

  return {
    table: () => index,
    gestureStarted: () => {
      gestures += 1;
    },
    gestureEnded: () => {
      gestures -= 1;
      gather();
    },
    gesturesRunning: () => gestures,
    serverKnown: () =>
      new Promise((resolve) => {
        if (getCoreFeatures().settled) return resolve();
        const stop = (): void => {
          clearTimeout(patience);
          off();
          resolve();
        };
        const off = subscribeCoreFeatures(() => {
          if (getCoreFeatures().settled) stop();
        });
        const patience = setTimeout(stop, index.launchPatienceMs);
      }),
  };
}

/**
 * Branche ce cache sur le moteur (une fois par `QueryClient` ; les appels suivants rendent le même). À appeler au
 * démarrage de l'app, après `startCoreSession()` ; sinon, le premier `useCoreQuery` s'en charge.
 */
export function attachCoreData(client: QueryClient): CoreData {
  const known = attached.get(client);
  if (known) return known;
  const data = createCoreData(client);
  attached.set(client, data);
  return data;
}

/** Ce que React Query lit d'une intention : sa clé mise à part, tout vient du tableau. */
export function readOptions(data: CoreData, intent: AnyIntent | null): { staleTime: () => number; gcTime: number; retry: false } {
  return {
    // Une FONCTION : le tableau peut arriver après la première image.
    staleTime: () => (intent ? (data.table().policyOf(intent).freshMs ?? Number.POSITIVE_INFINITY) : 0),
    gcTime: data.table().keepMs,
    // Le moteur a déjà ses reprises (`net/retry.rs`).
    retry: false,
  };
}

