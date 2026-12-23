/**
 * Parité des groupes (« Ranger par ») avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/groups/`) : chaque cas est une
 * intention `library.*` telle que la porte la reçoit.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  decadeOf, initialOf, letterLabel, letterRangeOf, ratingLabel, ratingStepOf,
  LIBRARY_GROUP_MODES, type GroupMode, type LibraryGroupMode,
} from "./groupModel";
import { libraryGroupCandidates, libraryGroupsFromCounts, type GroupCandidate, type LibraryGroupContext } from "./libraryGroups";
import { groupItems, type GroupableItem } from "./listGroups";

const GENRES = [
  { id: "g-action", name: "Action" }, { id: "g-drame", name: "Drame" }, { id: "g-anim", name: "Animation" },
  { id: "g-doc", name: "Documentaire" }, { id: "g-west", name: "Western" },
];
const base: LibraryGroupContext = { genres: GENRES, currentYear: 2026, genreIds: [], yearFrom: null, yearTo: null, ratingMin: null };
const CONTEXTS: Array<{ name: string; context: LibraryGroupContext }> = [
  { name: "sans filtre", context: base },
  { name: "aucun genre", context: { ...base, genres: [] } },
  { name: "deux genres filtrés", context: { ...base, genreIds: ["g-drame", "g-west", "g-inconnu"] } },
  { name: "années 1985 à 2004", context: { ...base, yearFrom: 1985, yearTo: 2004 } },
  { name: "depuis 2021", context: { ...base, yearFrom: 2021 } },
  { name: "jusqu'à 1969", context: { ...base, yearTo: 1969 } },
  { name: "jusqu'à 2090 (au-delà de l'année courante)", context: { ...base, yearTo: 2090 } },
  { name: "plage vide (début après la fin)", context: { ...base, yearFrom: 2010, yearTo: 2005 } },
  { name: "avant 1900", context: { ...base, yearFrom: 1850, yearTo: 1899 } },
  { name: "année courante 2030", context: { ...base, currentYear: 2030 } },
  { name: "année courante 1975", context: { ...base, currentYear: 1975 } },
  { name: "note minimale 7", context: { ...base, ratingMin: 7 } },
  { name: "note minimale 6.5", context: { ...base, ratingMin: 6.5 } },
  { name: "note minimale 9", context: { ...base, ratingMin: 9 } },
  { name: "note minimale 8", context: { ...base, ratingMin: 8 } },
  { name: "note minimale 3", context: { ...base, ratingMin: 3 } },
];

const CANDIDATES: ParityInput<{ mode: LibraryGroupMode; context: LibraryGroupContext }>[] = LIBRARY_GROUP_MODES.flatMap((mode) =>
  CONTEXTS.map(({ name, context }) => ({ name: `${mode} — ${name}`, input: { mode, context } })),
);

const COUNTS: Array<{ name: string; mode: LibraryGroupMode; context: LibraryGroupContext; counts: Array<number | null> }> = [
  { name: "genres : gros d'abord, deux petits réunis", mode: "genre", context: base, counts: [12, 40, 2, 1, 0] },
  { name: "genres : un seul petit garde son nom", mode: "genre", context: base, counts: [12, 40, 2, 0, 5] },
  { name: "genres : aucun petit, égalité de comptes", mode: "genre", context: base, counts: [7, 7, 3, 9, 7] },
  { name: "genres : tous petits", mode: "genre", context: base, counts: [1, 2, 0, 1, 2] },
  { name: "genres : tous vides", mode: "genre", context: base, counts: [0, 0, 0, 0, 0] },
  { name: "genres : un compte manque", mode: "genre", context: base, counts: [12, null, 2, 1, 0] },
  { name: "genres : la liste des comptes est trop courte", mode: "genre", context: base, counts: [12, 3] },
  { name: "décennies : les vides tombent", mode: "year", context: base, counts: [4, 0, 9, 0, 2, 1, 0] },
  { name: "lettres : les vides tombent", mode: "alpha", context: base, counts: [3, 0, 0, 5, 1, 0, 2, 0, 4] },
  { name: "note : comptes cumulés en tranches", mode: "rating", context: base, counts: [10, 25, 31, 60] },
  { name: "note : un palier vide, un cumul qui recule", mode: "rating", context: base, counts: [10, 10, 8, 20] },
  { name: "note : rien du tout", mode: "rating", context: base, counts: [0, 0, 0, 0] },
  { name: "note minimale 7 : deux paliers", mode: "rating", context: { ...base, ratingMin: 7 }, counts: [4, 11] },
  { name: "note : un compte manque", mode: "rating", context: base, counts: [10, 25, null, 60] },
];

const item = (id: string, extra: Partial<GroupableItem> = {}): GroupableItem =>
  ({ id, title: id, kind: "movie", animated: false, genres: [], year: null, rating: null, ...extra });
const LIST: GroupableItem[] = [
  item("a1", { title: "Élysée", genres: ["Drame", "Action"], year: 2014, rating: 8.4 }),
  item("a2", { title: "avatar", genres: ["Action"], year: 2009, rating: 7.9, kind: "movie" }),
  item("a3", { title: "Zorro", genres: ["Western"], year: 1957, rating: 6.2 }),
  item("a4", { title: "12 hommes en colère", genres: ["Drame"], year: 1957, rating: 9 }),
  item("a5", { title: "Çà", genres: ["Horreur"], year: 1990, rating: 5.5, kind: "other" }),
  item("a6", { title: "…et après", genres: [], year: null, rating: 0 }),
  item("a7", { title: "Naruto", kind: "series", animated: true, genres: ["Animation", "Action"], year: 2002, rating: 8 }),
  item("a8", { title: "Dark", kind: "series", genres: ["Drame"], year: 2017, rating: 7 }),
  item("a9", { title: "Øresund", kind: "series", genres: ["Drame"], year: 1970, rating: 6 }),
  item("a10", { title: "日本沈没", genres: [""], year: 1969, rating: null }),
  item("a11", { title: "Vertigo", genres: ["Thriller"], year: 1958, rating: 8.3 }),
  item("a12", { title: "  la haine", genres: ["Drame"], year: 1995, rating: 8.1 }),
  item("a13", { title: "Mad Max", genres: ["Action"], year: 1979, rating: 6.9 }),
];
const MODES: GroupMode[] = ["type", "genre", "alpha", "year", "rating"];
const LISTS: Array<{ name: string; items: GroupableItem[] }> = [
  { name: "liste vide", items: [] },
  { name: "liste mêlée", items: LIST },
  { name: "un seul petit genre, sans titre sans genre", items: LIST.filter((i) => ["a1", "a4", "a8", "a9", "a12", "a3"].includes(i.id)) },
  { name: "un genre nommé « other »", items: [item("o1", { genres: ["other"] }), item("o2", {}), item("o3", { genres: ["other"] }), item("o4", { genres: ["Drame"] })] },
  { name: "un identifiant en double", items: [item("d", { genres: ["Drame"] }), item("d", { genres: ["Action"] }), item("e", {})] },
];

const TITLES = [
  "Élysée", "avatar", "Zorro", "12 hommes", "…et après", "", "   ", "Øresund", "日本沈没", "Çà", "ñandú", "Ångström", "_x", "ǅungla",
  "ﬁn", "Ⅳ", "ⓐ", "é", "ｆullwidth", "7e ciel", "!Xóõ", "Þór", "ß", "ĳ", "Œuvre", "Łódź",
];
const RATINGS = [null, 0, -2, 0.1, 5.9, 6, 6.99, 7, 7.5, 8, 9.3, 10];
const YEARS = [null, 1899, 1969, 1970, 1979, 2014, 2026, -5];

describe("groupes — parité", () => {
  parityCases("library/library-group-candidates.cases.json", CANDIDATES, ({ mode, context }) => libraryGroupCandidates(mode, context));
  parityCases(
    "library/library-groups-from-counts.cases.json",
    COUNTS.map(({ name, mode, context, counts }) => ({
      name,
      input: { mode, candidates: libraryGroupCandidates(mode, context) as GroupCandidate[], counts },
    })),
    ({ mode, candidates, counts }) => libraryGroupsFromCounts(mode, candidates, counts.map((count) => count ?? undefined)),
  );
  parityCases(
    "library/group-items.cases.json",
    LISTS.flatMap(({ name, items }) => MODES.map((mode) => ({ name: `${mode} — ${name}`, input: { items, mode } }))),
    ({ items, mode }) => groupItems(items, mode),
  );
  parityCases(
    "library/group-title.cases.json",
    TITLES.map((title, index) => ({
      name: `« ${title} »`,
      input: { title, rating: RATINGS[index % RATINGS.length], year: YEARS[index % YEARS.length] },
    })),
    ({ title, rating, year }) => {
      const letterRange = letterRangeOf(title);
      const step = ratingStepOf(rating);
      return {
        initial: initialOf(title), letterRange, letterLabel: letterLabel(letterRange),
        ratingStep: step, ratingLabel: ratingLabel(step), decade: year === null ? null : decadeOf(year),
      };
    },
  );
});
