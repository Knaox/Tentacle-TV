/** Un texte du moteur (une clé et ses paramètres, ou un texte tel quel) écrit dans la langue de l'app. */
import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { SearchText } from "@tentacle-tv/core/generated/SearchText";
import { useCounts } from "@/hooks/useCounts";

export function useWords(): (text: SearchText | null | undefined) => string {
  const { t } = useTranslation(["watchlist", "search", "common", "mue", "library", "titleMobile", "homeMobile", "media", "reco"]);
  const { written } = useCounts();
  return useCallback((text) => {
    if (!text) return "";
    if (!text.key) return text.text ?? "";
    // `count` choisit le pluriel : il lui faut un nombre. Il s'écrit avec ses milliers.
    const params = Object.fromEntries(text.params.map(({ name, value }) => [name, value]));
    const said = "count" in params ? { ...params, count: Number(params.count), replace: { ...params, count: written(Number(params.count)) } } : params;
    return t(text.key as never, said as never) as unknown as string;
  }, [t, written]);
}
