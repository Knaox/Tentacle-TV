import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";

/**
 * Des phrases élidées par le moteur (« du Prestige », « d'Iron Man ») : une demande pour toute la liste. En attendant, rien :
 * une phrase qui se corrige sous les yeux se remarque plus qu'une phrase qui arrive.
 */
export function usePhrases(texts: readonly (string | undefined)[]): (string | undefined)[] {
  const { i18n } = useTranslation();
  const asked = JSON.stringify(texts.filter((text): text is string => !!text));
  const list = useMemo(() => JSON.parse(asked) as string[], [asked]);
  const said = useCoreQuery(list.length > 0 ? { domain: "discovery", type: "recoPhrases", texts: list, locale: i18n.language } : null);
  // Sans moteur, la phrase telle quelle vaut mieux qu'un vide.
  const answers = said.data ?? (said.status === "refused" ? list : null);
  let at = 0;
  return texts.map((text) => (text ? answers?.[at++] : undefined));
}
