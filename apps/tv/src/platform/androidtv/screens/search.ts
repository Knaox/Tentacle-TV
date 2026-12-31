import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { spokenQuery } from "@tentacle-tv/tv-core";
import { useSpeechRecognition, type SpeechNotice } from "../../../hooks/useSpeechRecognition";
import type { SearchDictation } from "../../shared/screens/searchDictation";

/**
 * L'applicateur Android TV de la RECHERCHE — le même écran que l'Apple TV, la
 * même règle (tv-core `search/` : le champ, la validation, la barre rendue au
 * retour d'une étagère, que l'applicateur commun déroule). Deux choses
 * changent, la SAISIE seulement :
 *
 * - le champ ouvre le clavier système d'Android (Gboard, clavier Leanback),
 *   comme il ouvre celui de tvOS, par le champ caché de la plateforme
 *   (`HiddenTextInput`) : verrouillé hors saisie, et rendu à la fermeture du
 *   clavier — sa fin de saisie (`onEndEditing`) suit, et le focus revient
 *   au CHAMP, là où l'Apple TV le rend (`keyboardClosed.android.ts`), ou au
 *   premier résultat après une validation — comme sur Apple TV ;
 * - la dictée est celle de l'APP, par la touche micro du clavier à l'écran
 *   (`useSpeechRecognition`, le module natif `VoiceRecognition`) — tvOS
 *   refuse le micro aux apps, Android le permet : la phrase reconnue remplace
 *   la saisie et mène aux résultats, comme une recherche récente choisie. La
 *   touche de recherche d'une télécommande qui en a une fait de même, depuis
 *   n'importe quel écran (`platform/voiceSource.android.ts`).
 *
 * BAS depuis le meilleur résultat (`useSearchTopExit`) : le même applicateur,
 * l'entrée `tvEntry` que la section native d'Android honore aussi.
 */

export { useSearchGroups, useSearchKeyboard, useSearchTopExit } from "../../tvos/screens/search";

export type { SearchDictation };

/** Pas encore de réponse : rien à l'écran, et un ordre d'écouter attend (`listen` absent). */
const UNKNOWN: SearchDictation = { dictation: "system", note: null };
/** Cet appareil ne sait pas écouter : l'ordre s'oublie. */
const NO_VOICE: SearchDictation = { ...UNKNOWN, listen: () => {} };
const NOTES: Record<SpeechNotice, string> = { denied: "search:tv.micDenied", unheard: "search:tv.micUnheard", failed: "search:tv.micFailed" };

/**
 * La dictée de l'app : la touche micro, qui écoute ou s'arrête ; la phrase
 * reconnue devient la saisie et mène aux résultats. La ligne sous le clavier
 * suit ce que vit le micro : il écoute, il est refusé, il n'a rien entendu. Un
 * appareil sans reconnaissance vocale n'a ni la touche ni la ligne.
 */
export function useSearchDictation(onResult: (text: string) => void): SearchDictation {
  const { i18n } = useTranslation();
  const { isListening, isPending, isAvailable, notice, startListening, stopListening } = useSpeechRecognition({
    onResult: (text) => onResult(spokenQuery(text)),
    locale: i18n.language,
  });
  const active = isListening || isPending;
  const onMic = useCallback(() => (active ? stopListening() : startListening()), [active, startListening, stopListening]);
  const listen = useCallback(() => {
    if (!active) startListening();
  }, [active, startListening]);
  return useMemo((): SearchDictation => {
    if (isAvailable === undefined) return UNKNOWN;
    if (!isAvailable) return NO_VOICE;
    const note = isListening ? "search:tv.listening" : notice ? NOTES[notice] : undefined;
    return { dictation: "systemAndKey", listening: isListening, note, onMic, listen };
  }, [isAvailable, isListening, notice, onMic, listen]);
}
