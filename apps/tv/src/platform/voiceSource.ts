import { NativeEventEmitter, NativeModules, type NativeModule } from "react-native";

/**
 * D'où vient une recherche faite à la voix hors du champ de saisie — POINT
 * D'ENTRÉE NEUTRE : ce fichier est celui de l'Apple TV, `voiceSource.android.ts`
 * son jumeau aux MÊMES noms.
 *
 * Apple TV : un appui bref sur le micro de la Siri Remote ouvre la dictée du
 * système par-dessus l'app, qui n'en reçoit que la phrase, au relâchement
 * (module natif `TentacleVoiceSearch`, tvOS 17.2). TENIR le micro hors du
 * clavier système appelle Siri : aucune app n'y peut rien.
 */

type VoiceSearchModule = NativeModule & { supported?: boolean; take: () => Promise<string | null> };

const native = NativeModules.TentacleVoiceSearch as VoiceSearchModule | undefined;

/** L'appui bref dicte dans l'app : à dire sous le clavier. */
export const REMOTE_MIC_SEARCHES = native?.supported === true;

/** `onVoice(phrase)` ; `onVoice(null)` : la télécommande demande d'écouter. */
export function listenVoiceSource(onVoice: (text: string | null) => void): () => void {
  if (!native || !REMOTE_MIC_SEARCHES) return () => {};
  const take = () => {
    native.take().then((text) => {
      if (text) onVoice(text);
    }, () => {});
  };
  const subscription = new NativeEventEmitter(native).addListener("voiceSearch", take);
  // La phrase qui a LANCÉ l'app est arrivée avant le JavaScript.
  take();
  return () => subscription.remove();
}
