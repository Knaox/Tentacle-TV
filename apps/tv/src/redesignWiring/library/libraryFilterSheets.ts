import { PLATFORMS } from "@tentacle-tv/shared";
import type { TFunction } from "i18next";
import { LIBRARY_GROUP_MODES, RATING_FLOORS, pickSort, yearChoices, type LibraryGroupMode } from "@tentacle-tv/tv-core";
import { DEFAULT_FILTERS, SORT_OPTIONS, type LibraryFilterState } from "../../hooks/libraryCatalogParams";
import type { ChoiceSheetModel, LibraryFilterKey, SheetOption } from "../../redesign/screens/library/libraryTypes";
import { groupModeLabel, ratingFloorLabel, sortLabel, statusLabel, type GenreOption } from "./libraryFilterModel";

/**
 * Les listes de choix d'une bibliothèque — « Ranger par », « Trier », et chaque
 * critère du volet « Filtrer » —, tirées de l'état des filtres, et l'effet d'un
 * choix sur cet état. Pur, comme `libraryFilterModel` : le banc UI en tire ses
 * scènes.
 */
export interface ChoiceContext {
  genres: readonly GenreOption[];
  /** Le rangement montré (sans genres : les lettres). */
  group: LibraryGroupMode;
  /** Les décennies où la bibliothèque a des titres ; inconnues : toutes. */
  decades: readonly number[] | null;
}

/** « Trier » : les cinq critères ; celui qui est retenu dit son sens. */
export function sortChoice(t: TFunction, f: Pick<LibraryFilterState, "sortBy" | "sortOrder">): ChoiceSheetModel {
  return {
    kind: "choice",
    filter: "sort",
    title: t("library:sort"),
    options: SORT_OPTIONS.map((sort) => {
      const selected = f.sortBy === sort.value;
      return { id: sort.value, label: selected ? sortLabel(t, f) : t(sort.label), selected };
    }),
  };
}

const ALL = "all";
const STATUSES = [null, "IsUnplayed", "IsResumable"] as const;

const years = (ctx: ChoiceContext) => yearChoices(new Date().getFullYear(), ctx.decades ? new Set(ctx.decades) : null);

function optionsOf(t: TFunction, key: LibraryFilterKey, f: LibraryFilterState, ctx: ChoiceContext): { title: string; options: SheetOption[] } | null {
  const all = (label: string, selected: boolean): SheetOption => ({ id: ALL, label, selected });
  switch (key) {
    case "group":
      return { title: t("library:groupBy"), options: LIBRARY_GROUP_MODES.map((mode) => ({ id: mode, label: groupModeLabel(t, mode), selected: mode === ctx.group })) };
    case "sort":
      return sortChoice(t, f);
    case "status":
      return { title: t("library:status"), options: STATUSES.map((status) => ({ id: status ?? ALL, label: statusLabel(t, status), selected: f.statusFilter === status })) };
    case "genres":
      return {
        title: t("common:genres"),
        options: [all(t("common:allGenres"), f.genreIds.length === 0), ...ctx.genres.map((g) => ({ id: g.id, label: g.name, selected: f.genreIds.includes(g.id) }))],
      };
    case "years":
      return {
        title: t("library:years"),
        options: [
          all(t("common:allYears"), f.yearFrom == null && f.yearTo == null),
          ...years(ctx).map((choice) => ({
            id: choice.id,
            label: choice.decade === null ? t("library:groupBefore", { year: choice.to + 1 }) : t("library:groupDecade", { decade: choice.decade }),
            selected: f.yearFrom === choice.from && f.yearTo === choice.to,
          })),
        ],
      };
    case "rating":
      return {
        title: t("common:ratingMin"),
        options: [all(t("common:ratingAny"), f.ratingMin == null), ...RATING_FLOORS.map((min) => ({ id: String(min), label: ratingFloorLabel(t, min), selected: f.ratingMin === min }))],
      };
    case "platforms":
      return {
        title: t("common:platforms"),
        options: [all(t("common:ratingAny"), f.platformIds.length === 0), ...PLATFORMS.map((p) => ({ id: String(p.id), label: p.name, selected: f.platformIds.includes(p.id) }))],
      };
    default:
      return null;
  }
}

export function choiceOf(t: TFunction, key: LibraryFilterKey, f: LibraryFilterState, ctx: ChoiceContext): ChoiceSheetModel | null {
  const found = optionsOf(t, key, f, ctx);
  return found ? { ...found, kind: "choice", filter: key } : null;
}

const toggle = <T,>(list: T[], value: T) => (list.includes(value) ? list.filter((x) => x !== value) : [...list, value]);

/** Un choix dans une liste : l'effet sur l'état des filtres. */
export function applyOption(f: LibraryFilterState, key: LibraryFilterKey, id: string): LibraryFilterState {
  const all = id === ALL;
  switch (key) {
    case "group": {
      const groupBy = LIBRARY_GROUP_MODES.find((mode) => mode === id);
      return groupBy ? { ...f, groupBy } : f;
    }
    case "sort": {
      const sort = SORT_OPTIONS.find((s) => s.value === id);
      return sort ? { ...f, ...pickSort(f, sort) } : f;
    }
    // Statut et Favoris s'excluent (règle du moteur, `PickStatus`).
    case "status":
      return { ...f, statusFilter: all ? null : id, isFavorite: all ? f.isFavorite : false };
    case "genres":
      return { ...f, genreIds: all ? [] : toggle(f.genreIds, id) };
    case "years": {
      const choice = yearChoices(new Date().getFullYear(), null).find((c) => c.id === id);
      return { ...f, yearFrom: choice?.from ?? null, yearTo: choice?.to ?? null };
    }
    case "rating":
      return { ...f, ratingMin: all ? null : Number(id) };
    case "platforms":
      return { ...f, platformIds: all ? [] : toggle(f.platformIds, Number(id)) };
    default:
      return f;
  }
}

/** Une ligne du volet qui BASCULE au lieu d'ouvrir une liste (Favoris) ; `null` : elle ouvre la sienne. */
export function toggleCriterion(f: LibraryFilterState, key: LibraryFilterKey): LibraryFilterState | null {
  return key === "favorites" ? { ...f, isFavorite: !f.isFavorite, statusFilter: f.isFavorite ? f.statusFilter : null } : null;
}

/** « Tout effacer » : les filtres tombent ; le rangement et le tri n'en sont pas, ils restent. */
export function clearFilters(f: LibraryFilterState): LibraryFilterState {
  return { ...DEFAULT_FILTERS, groupBy: f.groupBy, sortBy: f.sortBy, sortOrder: f.sortOrder };
}
