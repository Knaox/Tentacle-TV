import { useCallback, type MutableRefObject } from "react";
import { SETTINGS_PIN_KEY } from "@tentacle-tv/tv-core";

/**
 * Le retour du pavé de son code PIN dans Réglages › Compte (`onReturn` de
 * l'écran) : le focus rejoint la ligne « Code PIN », qui dit déjà le nouvel
 * état — jamais une ligne du volet qui avait mené au pavé.
 */
export function useOwnPinReturn(opened: MutableRefObject<boolean>): (contentKey: string | null) => string | null {
  return useCallback(
    (contentKey: string | null) => {
      if (!opened.current) return contentKey;
      opened.current = false;
      return SETTINGS_PIN_KEY;
    },
    [opened],
  );
}
