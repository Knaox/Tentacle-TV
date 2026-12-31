import { useCallback, useEffect, useRef, useState } from "react";
import { AppState, DeviceEventEmitter, NativeModules, PermissionsAndroid } from "react-native";

/**
 * Le micro de l'app, sur Android TV (module natif `VoiceRecognition`) ; tvOS
 * n'a pas ce module, Apple refuse le micro aux apps.
 *
 * - L'autorisation se demande au premier appui sur la touche micro, jamais
 *   avant, et seulement quand c'est l'app qui écoute (`inline`) : l'écran de
 *   dictée du système (`intent`) a la sienne.
 * - Rien de dit n'est journalisé.
 * - Quitter l'écran, ou l'app, coupe le micro.
 */

/** Pourquoi la dernière écoute n'a rien donné. */
export type SpeechNotice = "denied" | "unheard" | "failed";

interface SpeechOptions {
  onResult: (text: string) => void;
  /** La langue de l'app (`fr`, `en`) : celle où l'on parle. */
  locale: string;
}

interface VoiceModule {
  /** Comment cet appareil écoute ; rien : il ne sait pas. */
  mode: () => Promise<"inline" | "intent" | null>;
  startListening: (locale: string) => void;
  stopListening: () => void;
  cancel: () => void;
}

const voice = NativeModules.VoiceRecognition as VoiceModule | undefined;

async function micAllowed(): Promise<boolean> {
  const { RECORD_AUDIO } = PermissionsAndroid.PERMISSIONS;
  if (await PermissionsAndroid.check(RECORD_AUDIO)) return true;
  return (await PermissionsAndroid.request(RECORD_AUDIO)) === PermissionsAndroid.RESULTS.GRANTED;
}

export function useSpeechRecognition({ onResult, locale }: SpeechOptions) {
  const [phase, setPhase] = useState<"idle" | "pending" | "listening">("idle");
  // `undefined` : on ne sait pas encore, le module répond quelques images après l'écran.
  const [mode, setMode] = useState<"inline" | "intent" | null | undefined>(voice?.mode ? undefined : null);
  const [notice, setNotice] = useState<SpeechNotice | null>(null);
  const latest = useRef(onResult);
  latest.current = onResult;
  /** Le numéro de l'écoute demandée : une réponse à l'autorisation qui arrive après l'écran ne lance rien. */
  const request = useRef(0);

  useEffect(() => {
    if (!voice?.mode) return undefined;
    let shown = true;
    const settle = (found: "inline" | "intent" | null) => {
      if (shown) setMode(found);
    };
    voice.mode().then(settle, () => settle(null));
    const subscriptions = [
      DeviceEventEmitter.addListener("onListeningStarted", () => setPhase("listening")),
      DeviceEventEmitter.addListener("onVoiceResult", (text: string) => {
        setPhase("idle");
        if (text.trim()) latest.current(text);
        else setNotice("unheard");
      }),
      DeviceEventEmitter.addListener("onVoiceError", (reason: SpeechNotice | "cancelled") => {
        setPhase("idle");
        setNotice(reason === "cancelled" ? null : reason);
      }),
      // La demande d'autorisation et l'écran du système (`intent`) passent aussi par « background » : rien n'écoute
      // encore à ce moment-là, et leur réponse arrive au retour. Seule une écoute en cours se coupe ici.
      AppState.addEventListener("change", (state) => {
        if (state !== "background") return;
        voice.cancel();
        setPhase("idle");
      }),
    ];
    return () => {
      shown = false;
      request.current += 1;
      for (const subscription of subscriptions) subscription.remove();
      voice.cancel();
    };
  }, []);

  const startListening = useCallback(() => {
    if (!voice || !mode) return;
    const mine = ++request.current;
    setNotice(null);
    setPhase("pending");
    const allowed = mode === "inline" ? micAllowed() : Promise.resolve(true);
    allowed.catch(() => false).then((granted) => {
      if (mine !== request.current) return;
      if (granted) {
        voice.startListening(locale);
        return;
      }
      setPhase("idle");
      setNotice("denied");
    });
  }, [mode, locale]);

  /** Fini de parler : ce qui a été entendu se reconnaît, et arrive par `onResult`. */
  const stopListening = useCallback(() => {
    request.current += 1;
    voice?.stopListening();
    setPhase("idle");
  }, []);

  return { isListening: phase === "listening", isPending: phase === "pending", isAvailable: mode === undefined ? undefined : mode !== null, notice, startListening, stopListening };
}
