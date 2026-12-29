/**
 * ÉCRIRE un réglage d'Octave de cet appareil : c'est le moteur qui le garde (`octave.deviceSettings`), sous les clés et les
 * textes de toujours. L'app montre le choix tout de suite, et relit ces clés à l'ouverture, avant que le moteur soit là.
 */
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { OctaveDeviceSettingWrite } from "@tentacle-tv/core/generated/octave/OctaveDeviceSettingWrite";
import { whenCoreLaunched } from "@/core/coreLaunch";

/** Les réglages partent dans l'ordre des gestes : le dernier est celui qui reste. */
let last: Promise<unknown> = Promise.resolve();

export function sendOctaveSetting(set: OctaveDeviceSettingWrite): void {
  last = last.then(async () => {
    // Un lien peut allumer le mode avant que le moteur soit parti.
    await whenCoreLaunched();
    const door = await whenCoreDoorSettled();
    if (door) await askCore(door, { domain: "octave", type: "deviceSettings", tentacleLiquidGlass: true, inOctave: false, requestPending: false, asked: false, set });
  }).catch(() => undefined);
}
