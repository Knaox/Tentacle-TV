import { DeviceEventEmitter } from "react-native";

/**
 * La voix hors du champ de saisie, sur Android TV — le jumeau de
 * `voiceSource.ts`, aux MÊMES noms.
 *
 * Android remet à l'app la touche de RECHERCHE d'une télécommande
 * (`MainActivity.onSearchRequested`) : elle demande d'écouter, l'app tient le
 * micro (`useSpeechRecognition`). La touche Assistant de Google TV, elle, reste
 * au système : rien à l'écran ne promet qu'une touche de la télécommande dicte.
 */
export const REMOTE_MIC_SEARCHES = false;

export function listenVoiceSource(onVoice: (text: string | null) => void): () => void {
  const subscription = DeviceEventEmitter.addListener("tentacleSearchKey", () => onVoice(null));
  return () => subscription.remove();
}
