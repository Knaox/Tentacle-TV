/**
 * Les modules natifs du paquet, tels que JavaScript les voit. Chargés en OPTIONNEL : un binaire
 * construit avant le moteur ne les a pas, et l'app marche alors sans lui.
 */
import { requireOptionalNativeModule } from "expo";

export interface TentacleCoreNative {
  start(configJson: string): Promise<number>;
  dispatch(intentJson: string): Promise<string>;
  /** L'identité de l'app (JSON de `DeviceInfo`), que le natif rend ensuite au moteur. */
  setDevice(deviceJson: string): void;
  addListener(event: "TentacleCoreEvent", listener: (event: { json: string }) => void): { remove(): void };
}

/** La copie native des clés et les secrets de l'app (`store.ts` en donne la face typée). */
export interface TentacleStoreNative {
  snapshot(): string;
  replace(revision: number, json: string): boolean;
  get(key: string): string | null;
  write(key: string, value: string | null): void;
  acknowledge(key: string, value: string | null): void;
  clear(): void;
  setEngineKeys(keys: string[]): void;
  secretPeek(key: string): string | null;
  secretGet(key: string): Promise<string | null>;
  secretSet(key: string, value: string | null): Promise<null>;
  vaultClear(): Promise<null>;
  addListener(event: "TentacleStoreWritten", listener: (event: { key: string }) => void): { remove(): void };
}

/** La porte du moteur (`TentacleCoreModule.swift`, `TentacleCoreModule.kt`), si ce binaire la porte. */
export const coreModule = (): TentacleCoreNative | null => requireOptionalNativeModule<TentacleCoreNative>("TentacleCore");

/** Le rangement de l'app (`TentacleStoreModule.swift`, `TentacleStoreModule.kt`), si ce binaire le porte. */
export const storeModule = (): TentacleStoreNative | null => requireOptionalNativeModule<TentacleStoreNative>("TentacleStore");
