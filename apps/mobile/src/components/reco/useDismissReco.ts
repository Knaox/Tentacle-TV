import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { useCoreGesture } from "@tentacle-tv/api-client";
import { toast } from "@/kit/shell";
import { RECO_PAGE, withoutReco } from "./recoPage";

/**
 * « Ne plus me proposer » : le moteur le retient pour le compte, le titre quitte aussitôt toutes les rangées qui lisent la
 * page, et revient si le serveur refuse. `drop` et `back` : pour un écran qui tient sa propre copie de la page.
 */
export function useDismissReco({ drop, back }: { drop?: (key: string) => void; back?: () => void } = {}): (key: string) => void {
  const { t } = useTranslation();
  const { run } = useCoreGesture({
    ask: (key: string) => ({ domain: "discovery", type: "recoFeedback", itemKey: key, action: "dismissed" }),
    show: (key, cache) => cache.patch(RECO_PAGE, (page) => withoutReco(page, key)),
    done: () => toast({ text: t("homeMobile:dismissed"), icon: "check-bold" }),
    refused: () => { toast({ text: t("homeMobile:refused"), icon: "warning_circle-regular" }); back?.(); },
  });
  return useCallback((key) => { drop?.(key); void run(key); }, [drop, run]);
}
