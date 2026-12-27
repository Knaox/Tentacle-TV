/**
 * ÉCRIRE un réglage de cet appareil : c'est le moteur qui le garde (`core/…/accounts/handheld/device.rs`), sous les clés et les
 * textes de toujours. L'app, elle, montre le choix tout de suite et relit ces clés à l'ouverture, avant que le moteur soit là.
 */
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { DeviceSettingChange } from "@tentacle-tv/core/generated/DeviceSettingChange";

/** Les réglages partent dans l'ordre des gestes : le dernier est celui qui reste. */
let last: Promise<unknown> = Promise.resolve();

export function sendDeviceSetting(change: DeviceSettingChange): void {
  last = last.then(async () => {
    const door = await whenCoreDoorSettled();
    if (door) await askCore(door, { domain: "accounts", type: "deviceSettingSet", change });
  }).catch(() => undefined);
}
