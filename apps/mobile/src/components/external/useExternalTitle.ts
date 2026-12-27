import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useTitleState } from "@tentacle-tv/api-client";
import { titleKey, titleProvider, type TitleMediaType, type TitleProvider, type TitleState } from "@tentacle-tv/shared";
import { useActivePlugins } from "@/hooks/useActivePlugins";

/** L'identité TMDB d'une carte hors bibliothèque. */
export interface ExternalTitle {
  mediaType: TitleMediaType;
  tmdbId: number;
}

/** L'extension qui sait dire et faire quelque chose d'un titre absent, et sa langue. */
export function useTitleProvider(): { provider: TitleProvider | null; lang: string } {
  const { i18n } = useTranslation();
  const { data: plugins } = useActivePlugins();
  const provider = useMemo(() => titleProvider(plugins ?? []), [plugins]);
  return { provider, lang: (i18n.language || "fr").slice(0, 2) };
}

/** Où en est le titre d'une carte (sa pastille : « Demandé »…) — les cartes d'une rangée partent ensemble. */
export function useExternalTitleState(title: ExternalTitle | null): TitleState | null {
  const { provider, lang } = useTitleProvider();
  return useTitleState(provider, title ? titleKey(title.mediaType, title.tmdbId) : null, lang);
}
