/**
 * LE RANGEMENT DE L'APP vu du JavaScript : la copie native des clés `tentacle_*` et les secrets, que le
 * moteur lit et écrit sans passer par ici (`TentacleStore`, `TentacleSecrets`, Swift et Kotlin).
 * Lire et écrire sont SYNCHRONES ; seuls les secrets se relisent du trousseau en attendant.
 *
 * ⚠️ Les secrets sont des jetons : rien ici ne les journalise. Un échec du système est une promesse
 * rejetée, sans détail.
 */
import { storeModule } from "./nativeModules";

/** L'état de la copie, d'un bloc. */
export interface StoreSnapshot {
  /** Le numéro de cet état : `replace` n'aboutit que s'il n'a pas bougé. */
  revision: number;
  /** Faux : jamais remplie, ou illisible. */
  filled: boolean;
  values: Record<string, string>;
  /** Le carnet : clé écrite et pas encore recopiée → ce qu'AsyncStorage en avait (`null` : absente). */
  pending: Record<string, string | null>;
}

export interface NativeStore {
  snapshot(): StoreSnapshot;
  replace(revision: number, next: Pick<StoreSnapshot, "values" | "pending">): boolean;
  get(key: string): string | null;
  /** `null` efface. */
  write(key: string, value: string | null): void;
  /** AsyncStorage tient cette valeur : la clé quitte le carnet. */
  acknowledge(key: string, value: string | null): void;
  clear(): void;
  /** Les clés, secrets compris, que le moteur peut écrire. */
  setEngineKeys(keys: readonly string[]): void;
  /** Le secret déjà lu ou écrit depuis le lancement ; `null` sinon. */
  secretPeek(key: string): string | null;
  secretGet(key: string): Promise<string | null>;
  secretSet(key: string, value: string | null): Promise<void>;
  /** Vide le coffre du moteur (l'installation neuve). */
  vaultClear(): Promise<void>;
  /** Le nom de chaque clé que le moteur vient d'écrire, secrets compris. Rend de quoi se désabonner. */
  onEngineWrite(listener: (key: string) => void): () => void;
}

/** Le rangement natif ; `null` si ce binaire ne le porte pas. */
export function nativeStore(): NativeStore | null {
  const native = storeModule();
  if (!native) return null;
  return {
    snapshot: () => JSON.parse(native.snapshot()) as StoreSnapshot,
    replace: (revision, { values, pending }) => native.replace(revision, JSON.stringify({ values, pending })),
    get: (key) => native.get(key),
    write: (key, value) => native.write(key, value),
    acknowledge: (key, value) => native.acknowledge(key, value),
    clear: () => native.clear(),
    setEngineKeys: (keys) => native.setEngineKeys([...keys]),
    secretPeek: (key) => native.secretPeek(key),
    secretGet: (key) => native.secretGet(key),
    secretSet: async (key, value) => {
      await native.secretSet(key, value);
    },
    vaultClear: async () => {
      await native.vaultClear();
    },
    onEngineWrite: (listener) => {
      const subscription = native.addListener("TentacleStoreWritten", ({ key }) => listener(key));
      return () => subscription.remove();
    },
  };
}
