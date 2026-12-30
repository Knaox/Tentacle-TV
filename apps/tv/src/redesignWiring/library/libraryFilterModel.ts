import { PLATFORMS } from "@tentacle-tv/shared";
import { FILTER_CRITERIA, type FilterCriterion, type GroupMode, type LibraryGroupMode } from "@tentacle-tv/tv-core";
import type { TFunction } from "i18next";
import { SORT_OPTIONS, type LibraryFilterState } from "../../hooks/libraryCatalogParams";
import type { FilterMenuModel, FilterPillModel, FilterRowModel } from "../../redesign/screens/library/libraryTypes";

/**
 * Les quatre pastilles d'une bibliothèque et le volet « Filtrer », MIS EN MOTS
 * pour la vue (artefact « Mue TV », `tools` et `films-filtres`). Pur, sans
 * React ni données : le banc UI le monte tel quel sur ses titres, l'écran sur
 * le vrai catalogue.
 */

export interface GenreOption {
  id: string;
  name: string;
}

/** « 7 » ou « 7,5 ». */
export const ratingLabel = (value: number) => (Number.isInteger(value) ? String(value) : value.toFixed(1).replace(".", ","));

/** Le tri retenu : son nom, ou ce qu'il dit à l'envers. */
export function sortLabel(t: TFunction, f: Pick<LibraryFilterState, "sortBy" | "sortOrder">): string {
  const sort = SORT_OPTIONS.find((s) => s.value === f.sortBy) ?? SORT_OPTIONS[0];
  return t(f.sortOrder === sort.order ? sort.label : sort.reversed);
}

/** « Genre », « Couleur », « Année », « A → Z », « Note », « Type » : la valeur de « Ranger par ». */
export const groupModeLabel = (t: TFunction, mode: GroupMode): string => t(`library:group_${mode}`);

/** Les années retenues : « Années 1960 », « Avant 1950 » ; rien sans borne. */
export function yearsLabel(t: TFunction, f: Pick<LibraryFilterState, "yearFrom" | "yearTo">): string | null {
  if (f.yearFrom == null && f.yearTo == null) return null;
  if (f.yearFrom == null) return t("library:groupBefore", { year: (f.yearTo ?? 0) + 1 });
  return t("library:groupDecade", { decade: f.yearFrom });
}

export function statusLabel(t: TFunction, status: string | null): string {
  if (status === "IsUnplayed") return t("common:unwatched");
  if (status === "IsResumable") return t("common:inProgress");
  return t("common:allFilter");
}

export const ratingFloorLabel = (t: TFunction, min: number): string => t("library:groupRatingAtLeast", { min: ratingLabel(min) });

/** « Animation », « Animation +2 ». */
const many = (names: readonly string[]): string => (names.length === 1 ? names[0] : `${names[0]} +${names.length - 1}`);

const genreNames = (f: LibraryFilterState, genres: readonly GenreOption[]) => f.genreIds.flatMap((id) => genres.find((g) => g.id === id)?.name ?? []);
const platformNames = (f: LibraryFilterState) => f.platformIds.flatMap((id) => PLATFORMS.find((p) => p.id === id)?.name ?? []);

/** Ce que la page retient, un mot par filtre posé (le rangement et le tri n'en sont pas). */
export function activeFilterLabels(t: TFunction, f: LibraryFilterState, genres: readonly GenreOption[]): string[] {
  const years = yearsLabel(t, f);
  return [
    ...(f.statusFilter ? [statusLabel(t, f.statusFilter)] : []),
    ...(f.isFavorite ? [t("common:favorites")] : []),
    ...genreNames(f, genres),
    ...(years ? [years] : []),
    ...(f.ratingMin != null ? [ratingFloorLabel(t, f.ratingMin)] : []),
    ...platformNames(f),
  ];
}

/** Ranger par, Filtrer, Trier, Au hasard. */
export function pillsOf(t: TFunction, f: LibraryFilterState, genres: readonly GenreOption[], group: LibraryGroupMode): FilterPillModel[] {
  const active = activeFilterLabels(t, f, genres);
  return [
    { key: "group", icon: "layers", label: t("library:groupBy"), value: groupModeLabel(t, group) },
    { key: "filters", icon: "funnel", label: t("mue:library.filter"), value: active.length > 0 ? many(active) : undefined, active: active.length > 0 },
    { key: "sort", icon: "sort", label: t("library:sort"), value: sortLabel(t, f) },
    { key: "random", icon: "shuffle", label: t("mue:library.random") },
  ];
}

const ROWS: Readonly<Record<FilterCriterion, Pick<FilterRowModel, "icon"> & { label: string }>> = {
  status: { icon: "watched", label: "library:status" },
  favorites: { icon: "heart", label: "common:favorites" },
  genres: { icon: "film", label: "common:genres" },
  years: { icon: "calendar", label: "library:years" },
  rating: { icon: "starOutline", label: "common:ratingMin" },
  platforms: { icon: "trailer", label: "common:platforms" },
};

function rowValue(t: TFunction, criterion: FilterCriterion, f: LibraryFilterState, genres: readonly GenreOption[]): string {
  switch (criterion) {
    case "status":
      return statusLabel(t, f.statusFilter);
    case "favorites":
      return t(f.isFavorite ? "preferences:reglageActive" : "preferences:reglageDesactive");
    case "genres": {
      const names = genreNames(f, genres);
      return names.length > 0 ? many(names) : t("common:allGenres");
    }
    case "years":
      return yearsLabel(t, f) ?? t("common:allYears");
    case "rating":
      return f.ratingMin != null ? ratingFloorLabel(t, f.ratingMin) : t("common:ratingAny");
    case "platforms": {
      const names = platformNames(f);
      return names.length > 0 ? many(names) : t("common:ratingAny");
    }
  }
}

/** Le volet « Filtrer » ; `count` : les titres que gardent les filtres du moment. */
export function filterMenuOf(t: TFunction, f: LibraryFilterState, ctx: { library: string; count: number; genres: readonly GenreOption[] }): FilterMenuModel {
  return {
    kind: "menu",
    title: t("mue:library.filter"),
    note: `${ctx.library}, ${t("library:titles", { count: ctx.count })}`,
    rows: FILTER_CRITERIA.map((criterion) => ({
      key: criterion,
      icon: ROWS[criterion].icon,
      label: t(ROWS[criterion].label),
      value: rowValue(t, criterion, f, ctx.genres),
      on: criterion === "favorites" && f.isFavorite,
    })),
    applyLabel: t("common:showResultsCount", { count: ctx.count }),
    clearLabel: t("library:clearAll"),
  };
}
