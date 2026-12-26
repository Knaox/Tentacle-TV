/**
 * Le rangement natif en mémoire, pour les essais : les mêmes règles que `TentacleStore.swift` et
 * `TentacleStore.kt` (numéro d'état, carnet, accusé), éprouvées à part sur les vrais.
 */
import type { NativeStore, StoreSnapshot } from "@tentacle-tv/core-native";

export interface FakeNativeStore extends NativeStore {
  /** Une écriture du MOTEUR : elle prévient le JavaScript par le nom de la clé. */
  engineWrites(key: string, value: string | null): void;
  secrets: Map<string, string>;
  /** Le système refuse les secrets (téléphone verrouillé). */
  locked: boolean;
  vaultCleared: number;
  /** Les évènements arrivent au tour suivant, comme les vrais ; faux : ils se perdent (JavaScript endormi). */
  awake: boolean;
}

export function fakeNativeStore(initial?: Partial<Omit<StoreSnapshot, "revision">>): FakeNativeStore {
  let state: StoreSnapshot = {
    revision: 0,
    filled: initial?.filled ?? initial !== undefined,
    values: { ...initial?.values },
    pending: { ...initial?.pending },
  };
  const known = new Map<string, string | null>();
  const listeners = new Set<(key: string) => void>();
  const put = (key: string, value: string | null): void => {
    const before = state.values[key] ?? null;
    if (before === value) return;
    if (!(key in state.pending)) state.pending[key] = before;
    if (value === null) delete state.values[key];
    else state.values[key] = value;
    state.revision += 1;
  };
  const store: FakeNativeStore = {
    secrets: new Map(),
    locked: false,
    vaultCleared: 0,
    awake: true,
    snapshot: () => JSON.parse(JSON.stringify(state)) as StoreSnapshot,
    replace: (revision, next) => {
      if (revision !== state.revision) return false;
      state = { revision: revision + 1, filled: true, values: { ...next.values }, pending: { ...next.pending } };
      return true;
    },
    get: (key) => state.values[key] ?? null,
    write: put,
    acknowledge: (key, value) => {
      if (key in state.pending && (state.values[key] ?? null) === value) {
        delete state.pending[key];
        state.revision += 1;
      }
    },
    clear: () => {
      state = { revision: state.revision + 1, filled: true, values: {}, pending: {} };
    },
    setEngineKeys: () => {},
    secretPeek: (key) => known.get(key) ?? null,
    secretGet: async (key) => {
      if (store.locked) throw new Error("failed");
      known.set(key, store.secrets.get(key) ?? null);
      return known.get(key) ?? null;
    },
    secretSet: async (key, value) => {
      if (value === null) store.secrets.delete(key);
      else store.secrets.set(key, value);
      known.set(key, value);
    },
    vaultClear: async () => {
      store.vaultCleared += 1;
    },
    onEngineWrite: (listener) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    engineWrites: (key, value) => {
      if (key === "tentacle_token" || key === "tentacle_credentials" || key === "tentacle_account_session") {
        if (value === null) store.secrets.delete(key);
        else store.secrets.set(key, value);
        known.set(key, value);
      } else put(key, value);
      if (store.awake) queueMicrotask(() => listeners.forEach((listener) => listener(key)));
    },
  };
  return store;
}
