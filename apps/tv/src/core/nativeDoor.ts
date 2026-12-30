import { NativeEventEmitter, NativeModules } from "react-native";
import { createCoreDoor, type CoreDoor, type HostStorage } from "@tentacle-tv/core";
import { coreHostStorage } from "@tentacle-tv/api-client";
import { tvStorage } from "../storage/RNStorageAdapter";
import { TV_CLIENT_NAME, TV_DEVICE_NAME, TV_VERSION } from "./deviceIdentity";

/**
 * L'habit TV de la porte du moteur Rust : le module natif `TentacleEngine` (l'app TV n'embarque pas Expo, elle a donc son
 * relais à elle), et ce que l'app prête au moteur — son stockage (mêmes clés, mêmes formats), le coffre du trousseau pour
 * les jetons, et l'identité qu'elle annonce à Jellyfin.
 */

interface EngineModule {
  start(configJson: string): Promise<number>;
  dispatch(intentJson: string): Promise<string>;
  vaultGet(key: string): Promise<string | null>;
  vaultSet(key: string, value: string): Promise<null>;
  vaultRemove(key: string): Promise<null>;
  addListener(event: string): void;
  removeListeners(count: number): void;
}

const vaultOf = (native: EngineModule): HostStorage => ({
  getItem: (key) => native.vaultGet(key),
  setItem: async (key, value) => void (await native.vaultSet(key, value)),
  removeItem: async (key) => void (await native.vaultRemove(key)),
});

/** La porte du moteur ; `null` si ce binaire ne le porte pas. */
export function nativeTvDoor(): CoreDoor | null {
  const native = NativeModules.TentacleEngine as EngineModule | undefined;
  if (!native) return null;
  return createCoreDoor(
    {
      start: (configJson) => native.start(configJson),
      dispatch: (intentJson) => native.dispatch(intentJson),
      subscribe: (listener) => {
        new NativeEventEmitter(native).addListener("TentacleCoreEvent", ({ json }: { json: string }) => listener(json));
      },
    },
    {
      storage: coreHostStorage(tvStorage),
      vault: vaultOf(native),
      device: { platform: "tv", deviceName: TV_DEVICE_NAME, clientName: TV_CLIENT_NAME, appVersion: TV_VERSION },
    },
  );
}
