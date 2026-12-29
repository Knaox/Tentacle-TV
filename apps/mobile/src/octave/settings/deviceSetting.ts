/**
 * Octave (mobile) — un réglage de l'APPAREIL : lu une fois du stockage préchargé (`configureOctaveSettings`, à la racine, avant que
 * le moteur soit là : la première image en dépend), puis tenu en mémoire et suivi par `useSyncExternalStore`. L'écriture est au
 * moteur (`sendOctaveSetting`).
 *
 * ⚠️ Chaque clé doit être dans `STORAGE_KEYS` (`storage/storageKeys.ts`) et dans `ENGINE_KEYS` (`core/engineKeys.ts`) : sinon elle
 * n'est jamais relue au lancement suivant, ou jamais écrite.
 */

import { useSyncExternalStore } from "react";
import type { StorageAdapter } from "@tentacle-tv/api-client";
import type { OctaveDeviceSettingWrite } from "@tentacle-tv/core/generated/octave/OctaveDeviceSettingWrite";
import { sendOctaveSetting } from "./sendOctaveSetting";

type Reader = Pick<StorageAdapter, "getItem">;

export interface DeviceSetting<T> {
  get(): T;
  set(next: T): void;
  subscribe(listener: () => void): () => void;
  use(): T;
}

interface Spec<T> {
  key: string;
  /** La valeur gardée → la valeur en vigueur (défaut compris) ; `storage` pour un réglage qui hérite d'un autre. */
  read: (raw: string | null, storage: Reader) => T;
  /** Le réglage tel que le moteur l'écrit. */
  write: (value: T) => OctaveDeviceSettingWrite;
}

let storage: Reader | null = null;
const reloads: Array<() => void> = [];

export function deviceSetting<T>({ key, read, write }: Spec<T>): DeviceSetting<T> {
  let value = read(null, { getItem: () => null });
  const listeners = new Set<() => void>();
  const show = (next: T) => {
    value = next;
    for (const listener of [...listeners]) listener();
  };
  reloads.push(() => {
    const next = storage ? read(storage.getItem(key), storage) : value;
    if (!Object.is(next, value)) show(next);
  });
  const get = () => value;
  const subscribe = (listener: () => void) => {
    listeners.add(listener);
    return () => {
      listeners.delete(listener);
    };
  };
  return {
    get,
    set(next) {
      if (Object.is(next, value)) return;
      show(next);
      sendOctaveSetting(write(next));
    },
    subscribe,
    use: () => useSyncExternalStore(subscribe, get, get),
  };
}

/** Le stockage est prêt (hydraté) : chaque réglage relit sa clé. */
export function configureOctaveSettings(adapter: Reader): void {
  storage = adapter;
  for (const reload of reloads) reload();
}
