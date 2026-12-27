/** Ce que l'app dit d'elle à chaque vue : sa langue, son fuseau, sa taille, et ce qu'elle sait faire. */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { CoreRefusal } from "@tentacle-tv/api-client";
import { useKitSize } from "@/kit";
import type { ViewClientContext } from "../types";

const zone = (): string => {
  try { return Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC"; } catch { return "UTC"; }
};

/** Le code d'un refus du moteur : l'écran en tire ses mots. */
export const refusalOf = (error: unknown): string => (error instanceof CoreRefusal ? error.code : "internal");

export const languageOf = (language: string | undefined): string => ((language ?? "fr").startsWith("fr") ? "fr" : "en");

export function useViewLanguage(): string {
  return languageOf(useTranslation().i18n.language);
}

/** `arranged` : le moteur range la vue (mur, couleurs, jours, filtres posés) ; `titleMarks` : l'app sait poser les marques du compte. */
export function useViewClient(): ViewClientContext {
  const lang = useViewLanguage();
  const { pad } = useKitSize();
  return useMemo(() => ({ lang, client: "mobile", tz: zone(), screen: pad ? "wide" : "phone", titleMarks: true, arranged: true }), [lang, pad]);
}
