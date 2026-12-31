import type { SearchDictation } from "./shared/screens/searchDictation";
import { REMOTE_MIC_SEARCHES } from "./voiceSource";

/**
 * La saisie de la recherche — POINT D'ENTRÉE NEUTRE : ce fichier est celui de
 * l'Apple TV (clavier système et sa dictée), `searchInput.android.ts` son
 * jumeau aux MÊMES noms (clavier système + micro de l'app).
 */
export { useSearchGroups, useSearchKeyboard, useSearchTopExit } from "./tvos/screens/search";

/**
 * tvOS refuse le micro aux apps : c'est le système qui dicte. Un appui bref
 * sur le micro de la télécommande l'ouvre par-dessus l'écran, et la phrase
 * arrive par `voiceSource` ; avant tvOS 17.2, il n'y a que le clavier système,
 * qu'ouvre le champ.
 */
const SYSTEM: SearchDictation = REMOTE_MIC_SEARCHES ? { dictation: "system" } : { dictation: "system", note: "search:tv.dictationField" };

export function useSearchDictation(_onResult: (text: string) => void): SearchDictation {
  return SYSTEM;
}
