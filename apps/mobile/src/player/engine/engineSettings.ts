/**
 * Les réglages D'APPAREIL du lecteur : le moteur vidéo, l'Atmos du système, les sous-titres stylés par le lecteur avancé, leur
 * taille et leur place, l'écran calé sur la cadence du film. Ils suivent l'appareil (un téléphone décode, l'autre pas), pas le
 * compte. Le MOTEUR les tient (`accounts.deviceSettings`) : leurs clés, leurs bornes, leurs défauts. Ici, ce que l'app en montre.
 */
import { useSyncExternalStore } from "react";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { DeviceSettingChange } from "@tentacle-tv/core/generated/DeviceSettingChange";
import type { DeviceSettings } from "@tentacle-tv/core/generated/DeviceSettings";
import { whenCoreLaunched } from "@/core/coreLaunch";
import { sendDeviceSetting } from "@/core/deviceSettings";
import type { VideoEngineSetting } from "./types";

export interface EngineSettings {
  engine: VideoEngineSetting;
  /** iOS : laisser le système décoder l'E-AC-3 Atmos (remux serveur accepté). */
  preferSystemAtmos: boolean;
  /** Android : un ASS choisi va au lecteur avancé. */
  styledSubtitlesViaMpv: boolean;
  /** Facteur d'échelle des sous-titres du lecteur avancé (1 = taille de la piste). */
  subtitleScale: number;
  /** Position verticale en pourcentage (100 = bas de l'image). */
  subtitlePosition: number;
  /** Android : l'écran passe à la cadence du film (24 → 120 Hz sur un écran 120 Hz). */
  matchFrameRate: boolean;
}

/** Ce que l'app montre le temps que le moteur réponde : ses défauts à lui. */
let current: EngineSettings = {
  engine: "auto", preferSystemAtmos: false, styledSubtitlesViaMpv: true, subtitleScale: 1.6, subtitlePosition: 100, matchFrameRate: true,
};
/** Un geste fait avant la réponse l'emporte sur elle. */
let touched = false;
const listeners = new Set<() => void>();

const notify = (): void => {
  for (const listener of listeners) listener();
};

const shown = (settings: DeviceSettings): EngineSettings => ({
  engine: settings.player, preferSystemAtmos: settings.preferSystemAtmos, styledSubtitlesViaMpv: settings.styledSubtitles,
  subtitleScale: settings.subtitleScale, subtitlePosition: settings.subtitlePosition, matchFrameRate: settings.matchFrameRate,
});

/** Au lancement : ce que le moteur garde de cet appareil. */
export async function configureEngineSettings(): Promise<void> {
  await whenCoreLaunched();
  const door = await whenCoreDoorSettled();
  const reply = door ? await askCore(door, { domain: "accounts", type: "deviceSettings" }) : null;
  if (!reply?.ok || touched) return;
  current = shown(reply.data);
  notify();
}

export const getEngineSettings = (): EngineSettings => current;

/** Montré tout de suite ; le moteur l'écrit. */
export function setEngineSetting<K extends keyof EngineSettings>(key: K, value: EngineSettings[K]): void {
  if (current[key] === value) return;
  touched = true;
  current = { ...current, [key]: value };
  sendDeviceSetting({ setting: SETTING[key], value } as DeviceSettingChange);
  notify();
}

/** Le nom de chaque réglage au moteur. */
const SETTING = {
  engine: "player", preferSystemAtmos: "preferSystemAtmos", styledSubtitlesViaMpv: "styledSubtitles", subtitleScale: "subtitleScale",
  subtitlePosition: "subtitlePosition", matchFrameRate: "matchFrameRate",
} as const satisfies Record<keyof EngineSettings, DeviceSettingChange["setting"]>;

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useEngineSettings(): EngineSettings {
  return useSyncExternalStore(subscribe, getEngineSettings, getEngineSettings);
}
