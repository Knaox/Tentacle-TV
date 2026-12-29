import { Platform } from "react-native";
import { NativeModule, requireOptionalNativeModule } from "expo";

/** Où en est le son, app devant seulement : ce que l'écran dessine, quatre fois par seconde pendant l'écoute. */
export interface OctavePositionEvent {
  positionMs: number;
  durationMs: number | null;
  running: boolean;
}

type OctaveAudioEvents = { onPosition: (event: OctavePositionEvent) => void };

// `declare class` et non `interface` : c'est la forme que le type `NativeModule` d'expo-modules-core sait étendre.
declare class OctaveAudioNativeModule extends NativeModule<OctaveAudioEvents> {
  attach(): Promise<void>;
  level(): Promise<number | null>;
  /** Bancs de développement (iOS) : l'écran verrouillé tel que publié, et ses boutons rejoués. */
  debugState?: () => Promise<string>;
  debugRemote?: (command: string) => void;
  /** Une coupure du son par le système : `began`, `suspended`, `ended`, `resume` (finie, reprise offerte). */
  debugInterrupt?: (step: string) => void;
}

const native = requireOptionalNativeModule<OctaveAudioNativeModule>("OctaveAudio");

export function isOctaveAudioAvailable(): boolean {
  return native !== null;
}

/**
 * Relie le son au moteur Tentacle, en natif : ses ordres ne passent plus par ici. Sans effet s'ils se parlent déjà ;
 * la promesse se tient une fois que le moteur le sait. Le moteur doit être démarré.
 */
export async function attachOctaveAudio(): Promise<boolean> {
  if (!native) return false;
  await native.attach();
  return true;
}

export function onOctavePosition(listener: (event: OctavePositionEvent) => void): () => void {
  const subscription = native?.addListener("onPosition", listener);
  return () => subscription?.remove();
}

/** Le niveau du son qu'on entend (dBFS) ; `null` : rien de mesuré. */
export function octaveAudioLevel(): Promise<number | null> {
  return native ? native.level() : Promise.resolve(null);
}

/** Ce téléphone a un widget des playlists (iPhone, iPad) ; Android n'a que le mini-lecteur. */
export const hasPlaylistsWidget = native !== null && Platform.OS === "ios";

export const octaveAudioDebug = {
  state: () => native?.debugState?.(),
  remote: (command: string) => native?.debugRemote?.(command),
  interrupt: (step: string) => native?.debugInterrupt?.(step),
};
