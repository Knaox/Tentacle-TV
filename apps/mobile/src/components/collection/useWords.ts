/** Un texte du moteur (une clé et ses paramètres, ou un texte tel quel) écrit dans la langue de l'app. */
import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { SearchText } from "@tentacle-tv/core/generated/SearchText";

export function useWords(): (text: SearchText | null | undefined) => string {
  const { t } = useTranslation(["watchlist", "search", "common", "mue", "library"]);
  return useCallback((text) => {
    if (!text) return "";
    if (!text.key) return text.text ?? "";
    // `count` choisit le pluriel : il lui faut un nombre.
    const params = Object.fromEntries(text.params.map(({ name, value }) => [name, name === "count" ? Number(value) : value]));
    return t(text.key as never, params as never) as unknown as string;
  }, [t]);
}
