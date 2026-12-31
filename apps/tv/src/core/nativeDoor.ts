import { NativeEventEmitter, NativeModules } from "react-native";
import { createCoreDoor, type CoreDoor } from "@tentacle-tv/core";
import { TV_CLIENT_NAME, TV_DEVICE_NAME, TV_VERSION } from "./deviceIdentity";

/**
 * L'habit TV de la porte du moteur Rust : le module natif `TentacleEngine`, écrit une fois en Swift (Apple TV) et une fois
 * en Kotlin (Android TV). L'app TV n'embarque pas Expo, elle a donc son relais à elle ; tout ce qu'il relaie est commun
 * avec le mobile (`packages/core-native`).
 *
 * Ce que le moteur demande à la plateforme (clés de l'app, coffre, tri de texte, identité) est servi en NATIF : rien de
 * cela n'attend le JavaScript, qui monte les écrans pendant ce temps.
 */
interface EngineModule {
  configure(deviceJson: string, engineKeys: readonly string[]): void;
  start(configJson: string): Promise<number>;
  dispatch(intentJson: string): Promise<string>;
  /** Apple TV seulement : les écritures demandées par `Settings.set` sont faites. */
  keysSettled?(): Promise<null>;
  /** Android TV seulement : la valeur d'une clé telle que le natif vient de l'écrire. */
  readKey?(key: string): string | null;
  vaultClear(): Promise<null>;
  addListener(event: string): void;
  removeListeners(count: number): void;
}

export interface NativeEngine {
  /** Une porte neuve : la première, ou celle d'un nouvel essai (une porte ne démarre qu'une fois). */
  newDoor(): CoreDoor;
  /** Les clés que le moteur peut écrire, à partir de maintenant. */
  openKeys(keys: readonly string[]): void;
  /** Résolue quand la plateforme a pris ce que le JavaScript vient d'écrire. */
  keysSettled(): Promise<unknown>;
  /** Le nom de chaque clé que le moteur vient d'écrire, et sa valeur là où le JavaScript n'a pas d'autre façon de la relire. */
  onKeyWritten(listener: (key: string, value: string | null | undefined) => void): void;
  /** Vide le coffre du moteur : les jetons des comptes directs de cette TV. */
  clearVault(): Promise<void>;
}

const DEVICE = JSON.stringify({ platform: "tv", deviceName: TV_DEVICE_NAME, clientName: TV_CLIENT_NAME, appVersion: TV_VERSION });

/** Le moteur de ce binaire ; `null` s'il ne le porte pas. */
export function nativeEngine(): NativeEngine | null {
  const native = NativeModules.TentacleEngine as EngineModule | undefined;
  if (!native) return null;
  const events = new NativeEventEmitter(native);
  return {
    newDoor: () => createCoreDoor({
      start: (configJson) => native.start(configJson),
      dispatch: (intentJson) => native.dispatch(intentJson),
      subscribe: (listener) => {
        events.addListener("TentacleCoreEvent", ({ json }: { json: string }) => listener(json));
      },
    }),
    openKeys: (keys) => native.configure(DEVICE, keys),
    keysSettled: () => native.keysSettled?.() ?? Promise.resolve(),
    onKeyWritten: (listener) => {
      events.addListener("TentacleKeyWritten", ({ key }: { key: string }) => listener(key, native.readKey ? native.readKey(key) : undefined));
    },
    clearVault: async () => {
      await native.vaultClear();
    },
  };
}
