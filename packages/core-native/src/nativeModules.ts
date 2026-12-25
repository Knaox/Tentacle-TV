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

export interface TentacleVaultNative {
  vaultGet(key: string): Promise<string | null>;
  vaultSet(key: string, value: string): Promise<null>;
  vaultRemove(key: string): Promise<null>;
}

/** La porte du moteur (`TentacleCoreModule.swift`, `TentacleCoreModule.kt`), si ce binaire la porte. */
export const coreModule = (): TentacleCoreNative | null => requireOptionalNativeModule<TentacleCoreNative>("TentacleCore");

/** Le coffre de la plateforme (`TentacleVaultModule.swift`, `TentacleVaultModule.kt`), si ce binaire le porte. */
export const vaultModule = (): TentacleVaultNative | null => requireOptionalNativeModule<TentacleVaultNative>("TentacleVault");
