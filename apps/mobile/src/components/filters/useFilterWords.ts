/** Ce que chaque réglage dit de lui : dans la feuille (« 1927 à 2022 »), et en pastille sous la barre. */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useWords } from "@/components/collection/useWords";
import type { LibraryBrowseGesture } from "@tentacle-tv/core/generated/LibraryBrowseGesture";
import type { LibraryBrowseState } from "@tentacle-tv/core/generated/LibraryBrowseState";
import type { PlatformOption } from "@tentacle-tv/core/generated/PlatformOption";
import type { PosedFilter } from "@tentacle-tv/core/generated/PosedFilter";
import type { WallLanguage } from "@tentacle-tv/core/generated/WallLanguage";
import type { WallLanguages } from "@tentacle-tv/core/generated/WallLanguages";

type Languages = WallLanguages | null | undefined;
const nameOf = (options: readonly WallLanguage[] | undefined, code: string) => options?.find((one) => one.code === code)?.name ?? code;

export function useFilterWords(state: LibraryBrowseState | null, platforms: readonly PlatformOption[], languages: Languages) {
  const { t } = useTranslation(["common", "library"]);
  return useMemo(() => {
    const years = state && (state.yearFrom !== null || state.yearTo !== null) ? yearsWord(state.yearFrom, state.yearTo) : null;
    const chosen = platforms.filter((one) => state?.platformIds.includes(one.id)).map((one) => one.name);
    return {
      audio: state?.audioLang ? nameOf(languages?.audio, state.audioLang) : t("common:allFilter"),
      subtitles: state?.subtitleLang ? nameOf(languages?.subtitle, state.subtitleLang) : t("common:allFilter"),
      platforms: chosen.length > 0 ? chosen.join(", ") : t("common:allYears"),
      years: years ?? t("common:allYears"),
      rating: state?.ratingMin != null ? `${state.ratingMin} ${t("library:ratingAndUp")}` : t("common:ratingAny"),
    };
  }, [state, platforms, languages, t]);
}

const yearsWord = (from: number | null, to: number | null): string => (from === to ? String(from) : `${from ?? "…"} – ${to ?? "…"}`);

export interface FilterChipWord {
  key: string;
  label: string;
  /** Le geste qui le retire. */
  remove: LibraryBrowseGesture;
}

/** Les filtres posés, un par pastille : on la touche, il s'en va. Le moteur dit lesquels ; les noms sont ceux de la page. */
export function useFilterChips(
  posed: readonly PosedFilter[], genres: readonly { id: string; name: string }[], platforms: readonly PlatformOption[], languages?: Languages,
): FilterChipWord[] {
  const { t } = useTranslation(["common", "library"]);
  const words = useWords();
  return useMemo(() => {
    const label = ({ kind, id, label: said }: PosedFilter): string => {
      if (said || id === null) return words(said);
      switch (kind) {
        case "genre": return genres.find((one) => one.id === id)?.name ?? id;
        case "platform": return platforms.find((one) => String(one.id) === id)?.name ?? id;
        case "rating": return `${id} ${t("library:ratingAndUp")}`;
        case "audio": return t("common:filterAudioChip", { name: nameOf(languages?.audio, id) });
        case "subtitles": return t("common:filterSubtitleChip", { name: nameOf(languages?.subtitle, id) });
        default: return id;
      }
    };
    return posed.map((one) => ({ key: `${one.kind}${one.id ?? ""}`, label: label(one), remove: one.remove }));
  }, [posed, genres, platforms, languages, t, words]);
}
