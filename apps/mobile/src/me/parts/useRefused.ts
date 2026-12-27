/** Un réglage que le serveur n'a pas pris : il est déjà revenu à sa place, un avis dit pourquoi. */
import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";

const NO_NETWORK: ReadonlySet<string> = new Set(["server_unavailable", "jellyfin_unavailable"]);

export function useRefused(): (code: string) => void {
  const { t } = useTranslation("settingsMobile");
  return useCallback((code: string) => {
    haptic("notice");
    toast({ text: t(NO_NETWORK.has(code) ? "me.refusedNetwork" : "me.refused"), icon: "warning_circle-regular", duration: 4200 });
  }, [t]);
}
