/** Ce que chaque réglage dit de lui : dans la feuille (« 1927 à 2022 »), et en pastille sous la barre. */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { LibraryBrowseGesture } from "@tentacle-tv/core/generated/LibraryBrowseGesture";
import type { LibraryBrowseState } from "@tentacle-tv/core/generated/LibraryBrowseState";
import type { PlatformOption } from "@tentacle-tv/core/generated/PlatformOption";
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
      platforms: chosen.length > 0 ? chosen.join(", ") : t("common:allFilter"),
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

/** Les filtres posés, un par pastille : on la touche, il s'en va. Ni le tri, ni la recherche. */
export function useFilterChips(
  state: LibraryBrowseState | null, genres: readonly { id: string; name: string }[], platforms: readonly PlatformOption[],
  languages?: Languages,
): FilterChipWord[] {
  const { t } = useTranslation(["common", "library"]);
  return useMemo(() => {
    if (!state) return [];
    const chips: FilterChipWord[] = [];
    if (state.statusFilter) {
      chips.push({ key: "status", label: t(state.statusFilter === "IsResumable" ? "common:inProgress" : "common:unwatched"), remove: { kind: "setStatusFilter", value: null } });
    }
    for (const id of state.genreIds) chips.push({ key: `g${id}`, label: genres.find((one) => one.id === id)?.name ?? id, remove: { kind: "toggleGenre", id } });
    for (const id of state.platformIds) chips.push({ key: `p${id}`, label: platforms.find((one) => one.id === id)?.name ?? String(id), remove: { kind: "togglePlatform", id } });
    if (state.yearFrom !== null || state.yearTo !== null) chips.push({ key: "years", label: yearsWord(state.yearFrom, state.yearTo), remove: { kind: "clearYears" } });
    if (state.ratingMin !== null) chips.push({ key: "rating", label: `${state.ratingMin} ${t("library:ratingAndUp")}`, remove: { kind: "clearRating" } });
    if (state.isFavorite) chips.push({ key: "favorite", label: t("common:favorites"), remove: { kind: "setIsFavorite", value: false } });
    if (state.audioLang) chips.push({ key: "audio", label: t("common:filterAudioChip", { name: nameOf(languages?.audio, state.audioLang) }), remove: { kind: "setAudioLang", value: null } });
    if (state.subtitleLang) chips.push({ key: "subs", label: t("common:filterSubtitleChip", { name: nameOf(languages?.subtitle, state.subtitleLang) }), remove: { kind: "setSubtitleLang", value: null } });
    return chips;
  }, [state, genres, platforms, languages, t]);
}
