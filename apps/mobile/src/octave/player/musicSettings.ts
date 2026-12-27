/**
 * Les deux réglages d'écoute de l'appareil, tenus par le MOTEUR (`octave.deviceSettings`) : la transition douce et la lecture
 * continue. Il les écrit et les applique aussitôt, même pendant l'écoute ; ici on les montre.
 */
import { useSyncExternalStore } from "react";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { OctaveDeviceSettingWrite } from "@tentacle-tv/core/generated/octave/OctaveDeviceSettingWrite";

interface MusicSettings {
  /** La durée du fondu (ms) ; 0 : coupé. */
  crossfadeMs: number;
  /** La file finie, des titres suggérés s'enchaînent. */
  continuous: boolean;
}

// Ce que rend le moteur sur un appareil neuf ; sa réponse le remplace dès l'ouverture d'Octave.
let settings: MusicSettings = { crossfadeMs: 5_000, continuous: true };
let read = false;
const watchers = new Set<() => void>();

function show(next: MusicSettings): void {
  settings = next;
  watchers.forEach((tell) => tell());
}

async function ask(set?: OctaveDeviceSettingWrite): Promise<void> {
  const door = await whenCoreDoorSettled();
  if (!door) return;
  const answer = await askCore(door, { domain: "octave", type: "deviceSettings", tentacleLiquidGlass: true, inOctave: false, requestPending: false, asked: false, ...(set ? { set } : {}) });
  if (answer.ok) show({ crossfadeMs: answer.data.crossfadeMs, continuous: answer.data.continuous });
}

function subscribe(tell: () => void): () => void {
  watchers.add(tell);
  if (!read) {
    read = true;
    void ask();
  }
  return () => { watchers.delete(tell); };
}

function useSetting<K extends keyof MusicSettings>(name: K): MusicSettings[K] {
  const get = () => settings[name];
  return useSyncExternalStore(subscribe, get, get);
}

export const useCrossfadeMs = (): number => useSetting("crossfadeMs");
export const useContinuous = (): boolean => useSetting("continuous");

export function setCrossfadeMs(ms: number): void {
  show({ ...settings, crossfadeMs: ms });
  void ask({ setting: "crossfade", value: Math.round(ms) });
}

export function setContinuous(on: boolean): void {
  show({ ...settings, continuous: on });
  void ask({ setting: "continuous", value: on });
}
