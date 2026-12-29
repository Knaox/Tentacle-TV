/**
 * LE CACHE D'UNE APP, tenu par le moteur : ce fichier branche un `QueryClient` sur lui, une fois.
 *
 * - le tableau de fraîcheur est lu au démarrage (`freshness/table`) ;
 * - ce que le moteur a gardé du dernier lancement se montre tout de suite (`freshness/launch`) ;
 * - `freshness/stale` : ce qui est montré se relit, le reste à sa prochaine visite. Plusieurs annonces du même
 *   geste n'en font qu'une, et aucune relecture ne part tant qu'un geste court (elle montrerait l'état d'avant) ;
 * - `freshness/rights` : un droit du compte a changé, ce qui est montré se relit et le reste s'oublie ;
 * - `freshness/everything` : un autre compte ou un autre serveur, tout s'oublie.
 */
import type { CoreDoor, CoreEvent } from "@tentacle-tv/core";
import type { Query, QueryClient, QueryKey } from "@tanstack/react-query";
import { askCore, within } from "../askCore";
import { onCoreDoorReady, whenCoreDoorSettled } from "../coreDoorStore";
import { getCoreFeatures, subscribeCoreFeatures } from "../coreFeatures";
import { coreKey, intentOfKey, type AnyIntent } from "./coreKey";
import { indexTable, NO_TABLE, noNews, perishes, type FreshnessIndex, type StaleNews } from "./freshness";

/** Les annonces d'un même geste arrivent d'un trait : le temps de les réunir. */
export const NEWS_GATHER_MS = 50;
/** Les nouvelles qui s'enchaînent (vingt titres qui arrivent) se regroupent de plus en plus, jusqu'à ce pas. */
const NEWS_CROWD_MS = 600;
/** Une seconde sans relecture : la foule est passée. */
const NEWS_CALM_MS = 1_000;

/** Ce que le dernier lancement a gardé se lit sur l'appareil, en quelques millisecondes : un moteur plus lent n'est plus attendu. */
export const OPENING_PATIENCE_MS = 1_000;

export interface CoreData {
  /** Le tableau du moteur ; l'ordinaire tant qu'il n'est pas lu. */
  table(): FreshnessIndex;
  /** Un geste part, puis finit : rien ne se relit entre les deux. */
  gestureStarted(): void;
  gestureEnded(): void;
  gesturesRunning(): number;
  /** Le tableau est lu, et ce que le dernier lancement avait gardé est posé : avant, on ne sait pas si une lecture en a. */
  opened(): Promise<void>;
  /** Attend, au lancement, que le serveur ait dit ce qu'il sait faire. */
  serverKnown(): Promise<void>;
  /** Cette lecture part maintenant : ce qui s'était périmé AVANT elle ne la fera pas repartir. */
  asking(key: QueryKey): void;
}

const attached = new WeakMap<QueryClient, CoreData>();
const isCore = (query: Query): boolean => intentOfKey(query.queryKey) !== null;

function createCoreData(client: QueryClient): CoreData {
  let index = NO_TABLE;
  let news: StaleNews = noNews();
  let gathering: ReturnType<typeof setTimeout> | null = null;
  let gestures = 0;
  let opening: Promise<unknown> = Promise.resolve();
  /** Combien de comptes se sont suivis sur ce cache. */
  let accounts = 0;
  // L'ordre des choses, sans horloge : une question posée après une nouvelle a déjà la réponse d'après.
  let order = 0;
  const askedAt = new WeakMap<Query, number>();
  /** Combien de relectures se sont suivies de près, et quand la dernière est partie. */
  let crowd = 0;
  let lastRead = 0;

  const flush = (): void => {
    gathering = null;
    if (gestures > 0) return; // `gestureEnded` y revient
    const current = news;
    news = noNews();
    if (current.about.size === 0 && current.titlesMoved === 0) return;
    lastRead = Date.now();
    crowd += 1;
    void client.invalidateQueries({
      predicate: (query) => {
        const intent = intentOfKey(query.queryKey);
        return intent !== null && perishes(index.policyOf(intent), query.state.data, current, askedAt.get(query) ?? 0);
      },
    });
  };
  const gather = (): void => {
    if (gathering !== null) return;
    if (Date.now() - lastRead > NEWS_CALM_MS) crowd = 0;
    // Les trois premières tout de suite : un geste, puis son écho, ne se font jamais attendre.
    gathering = setTimeout(flush, Math.min(NEWS_CROWD_MS, NEWS_GATHER_MS * 2 ** Math.max(0, crowd - 2)));
  };

  const showLastLaunch = async (door: CoreDoor): Promise<void> => {
    const mine = accounts;
    const kept = await askCore(door, { domain: "freshness", type: "launch" });
    // Le compte a changé pendant la question : ce qu'elle rapporte est à l'autre.
    if (!kept.ok || mine !== accounts) return;
    for (const { intent, data, savedAtMs } of kept.data) {
      const key = coreKey(intent as AnyIntent);
      // Une réponse arrivée entre-temps est plus neuve.
      if (client.getQueryData(key) === undefined) client.setQueryData(key, data, { updatedAt: savedAtMs });
    }
  };

  const forget = (door: CoreDoor): void => {
    accounts += 1;
    news = noNews();
    client.removeQueries({ predicate: (query) => isCore(query) && !query.isActive() });
    // Avant la relecture : elle attend de savoir ce que cette séance avait gardé.
    opening = showLastLaunch(door);
    void client.resetQueries({ predicate: isCore });
  };

  const follow = (door: CoreDoor, event: CoreEvent): void => {
    if (event.domain !== "freshness") return;
    if (event.type === "everything") {
      if (event.forget) forget(door);
      else void client.invalidateQueries({ predicate: isCore });
      return;
    }
    if (event.type === "rights") {
      // Un retour en arrière ne remontre pas une liste d'avant ; ce qui est à l'écran garde ses données le temps de la relecture.
      client.removeQueries({ type: "inactive", predicate: isCore });
      void client.invalidateQueries({ predicate: isCore });
      return;
    }
    order += 1;
    for (const subject of event.about) news.about.set(subject, order);
    if (event.titles) {
      news.titlesMoved = order;
      for (const id of event.titles) news.titles.set(id, order);
    }
    gather();
  };

  onCoreDoorReady((door) => {
    door.subscribe((event) => follow(door, event));
    const table = askCore(door, { domain: "freshness", type: "table" }).then((read) => {
      if (read.ok) index = indexTable(read.data);
    });
    opening = Promise.all([table, showLastLaunch(door)]);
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
    opened: async () => {
      await whenCoreDoorSettled();
      await within(opening, OPENING_PATIENCE_MS, undefined);
    },
    asking: (key) => {
      const query = client.getQueryCache().find({ queryKey: key, exact: true });
      if (query) askedAt.set(query, ++order);
    },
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

