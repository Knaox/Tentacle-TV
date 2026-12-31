import { useCallback, useEffect, useState } from "react";
import { useRecoHold } from "@tentacle-tv/api-client";
import { heldAsked, withAsked, type AskedTitles } from "@tentacle-tv/tv-core";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";

/**
 * Tient la carte d'une recommandation qu'OK vient de demander, jusqu'à ce que le
 * focus sorte de sa rangée (tv-core `titles/askedHold`). À appeler AVANT la demande :
 * sa réponse retire le titre des recommandations, sauf d'une carte tenue.
 */
export function useAskedHold(focus: FocusStore): (rowKey: string, titleKey: string) => void {
  const [asked, setAsked] = useState<AskedTitles | null>(null);
  useRecoHold(asked?.keys ?? null);
  const some = asked !== null;
  useEffect(() => {
    if (!some) return undefined;
    return focus.subscribe((key, focused, passing) => {
      if (focused && !passing) setAsked((now) => heldAsked(now, key));
    });
  }, [some, focus]);
  return useCallback((rowKey, titleKey) => setAsked((now) => withAsked(now, rowKey, titleKey)), []);
}
