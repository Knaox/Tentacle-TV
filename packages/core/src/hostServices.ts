/**
 * Les SERVICES DE LA PLATEFORME, vus de l'app — ce que le cœur ne peut pas
 * faire seul : lire et écrire le stockage de l'app (les clés `tentacle_*`
 * d'aujourd'hui, mêmes noms, mêmes formats), garder un jeton au coffre, dire
 * qui est cet appareil — et classer du texte comme `localeCompare` : les
 * règles de chaque langue (ICU) sont dans le moteur JavaScript, pas dans le
 * cœur.
 *
 * La porte reste à trois fonctions : le cœur DEMANDE par un évènement
 * (`{ domain: "host", type: "request", id, request }`), l'app RÉPOND par une
 * intention (`{ domain: "host", type: "response", id, result }`). C'est
 * `createCoreDoor(habit, services)` qui fait l'aller-retour ; une app ne voit
 * jamais ces messages.
 *
 * ⚠️ Ces messages portent des jetons : rien ici ne les journalise.
 */
import type { DeviceInfo } from "./generated/DeviceInfo";
import type { HostRequest } from "./generated/HostRequest";
import type { HostResult } from "./generated/HostResult";
import type { TextCollation } from "./generated/TextCollation";

/**
 * Un rangement à clés de la plateforme. Le `StorageAdapter` des apps
 * (`@tentacle-tv/api-client`) en est un : il se passe tel quel.
 */
export interface HostStorage {
  getItem(key: string): string | null | Promise<string | null>;
  setItem(key: string, value: string): void | Promise<void>;
  removeItem(key: string): void | Promise<void>;
}

export interface HostServices {
  /**
   * Le stockage de l'app — CELUI d'aujourd'hui (localStorage, AsyncStorage) :
   * une app mise à jour doit y retrouver sa session.
   *
   * ⚠️ React Native : le stockage se remplit de façon asynchrone au
   * démarrage. Ne démarrer le cœur qu'après, ou donner un rangement dont
   * `getItem` attend la fin du remplissage — sinon le cœur lit du vide.
   */
  storage: HostStorage;
  /**
   * Le coffre de la plateforme (Keychain, Keystore), pour les jetons. Une
   * plateforme sans coffre (TV, web) donne ICI son stockage, en le sachant ;
   * absent : le cœur s'entend dire « pas de coffre » (le serveur).
   */
  vault?: HostStorage;
  /** L'identité de l'appareil : ce que l'app annonce à Jellyfin aujourd'hui. */
  device: DeviceInfo | (() => DeviceInfo | Promise<DeviceInfo>);
}

const UNSUPPORTED: HostResult = { kind: "failed", code: "unsupported" };

/** `new Intl.Collator(locale, options)` ; une langue que le moteur refuse retombe sur celle de l'appareil. */
function collatorOf({ locale, sensitivity, numeric }: TextCollation): Intl.Collator {
  // Une option absente reste ABSENTE : `localeCompare(b)` et `localeCompare(b, undefined, {})` doivent valoir pareil.
  const options: Intl.CollatorOptions = { ...(sensitivity ? { sensitivity } : {}), ...(numeric ? { numeric: true } : {}) };
  try {
    return new Intl.Collator(locale ?? undefined, options);
  } catch {
    return new Intl.Collator(undefined, options);
  }
}

/**
 * Le RANG de chaque clé, dans l'ordre des clés : deux clés que la langue tient
 * pour égales (`compare` rend 0) ont le même rang. C'est ce que le cœur
 * demande pour trier « comme `localeCompare` » — dans un sens ou dans
 * l'autre, sur un ou plusieurs critères — sans porter ICU.
 */
export function collateRanks(keys: readonly string[], collation: TextCollation): number[] {
  const collator = collatorOf(collation);
  const order = keys.map((_, index) => index).sort((a, b) => collator.compare(keys[a]!, keys[b]!));
  const ranks = new Array<number>(keys.length).fill(0);
  let rank = 0;
  order.forEach((index, position) => {
    if (position > 0 && collator.compare(keys[order[position - 1]!]!, keys[index]!) !== 0) rank += 1;
    ranks[index] = rank;
  });
  return ranks;
}

/** Sert UNE demande du cœur. Ne lève jamais : un échec est une réponse. */
export async function answerHostRequest(services: HostServices | undefined, request: HostRequest): Promise<HostResult> {
  // Le tri de texte ne demande rien à l'app : le moteur JavaScript suffit.
  if (request.kind === "collate") {
    try {
      return { kind: "ranks", ranks: collateRanks(request.keys, request.collation) };
    } catch {
      return { kind: "failed", code: "failed" };
    }
  }
  if (!services) return UNSUPPORTED;
  try {
    switch (request.kind) {
      case "storageGet":
        return { kind: "value", value: (await services.storage.getItem(request.key)) ?? null };
      case "storageSet":
        await services.storage.setItem(request.key, request.value);
        return { kind: "done" };
      case "storageRemove":
        await services.storage.removeItem(request.key);
        return { kind: "done" };
      case "vaultGet":
        if (!services.vault) return UNSUPPORTED;
        return { kind: "value", value: (await services.vault.getItem(request.key)) ?? null };
      case "vaultSet":
        if (!services.vault) return UNSUPPORTED;
        await services.vault.setItem(request.key, request.value);
        return { kind: "done" };
      case "vaultRemove":
        if (!services.vault) return UNSUPPORTED;
        await services.vault.removeItem(request.key);
        return { kind: "done" };
      case "deviceInfo":
        return { kind: "deviceInfo", device: typeof services.device === "function" ? await services.device() : services.device };
      default:
        // Une demande d'un cœur plus récent que cette app.
        return UNSUPPORTED;
    }
  } catch {
    // Le message de la plateforme ne remonte pas : il peut porter une valeur.
    return { kind: "failed", code: "failed" };
  }
}

/** Un rangement en mémoire — pour les tests et les sondes. */
export function memoryHostStorage(initial: Record<string, string> = {}): HostStorage & { entries(): Record<string, string> } {
  const values = new Map(Object.entries(initial));
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => {
      values.set(key, value);
    },
    removeItem: (key) => {
      values.delete(key);
    },
    entries: () => Object.fromEntries(values),
  };
}
