/**
 * Parité de la recherche par le texte avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/search/text.rs`) : intentions
 * `library.searchNormalize`, `searchFallbackTerm`, `searchScores`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { fallbackTerm, matchesSearch, normalizeSearch, searchScore } from "./textSearch";

const VALUES = [
  "", "   ", "Élysée", "L'Été indien", "SPIDER-MAN: No Way Home", "spider man", "Amélie  Poulain\t(2001)", "WALL·E", "Ça — chapitre 2",
  "«Les Misérables»", "naïve façade", "Þór & Loki", "Ǖber", "İstanbul", "ΑΘΉΝΑ", "ΟΔΥΣΣΕΎΣ", "ς σ Σ", "한국 영화", "가나다", "日本沈没！２０２０",
  "ｆｕｌｌ ｗｉｄｔｈ", "a b﻿c d", "é vs é", "ñ Ñ ñ", "Ångström Å", ";;··", "ﬁn de siècle", "Dž ǆ Ǆ", "ß ẞ",
  "x̣́ ỵ́", "🎬 Ciné 🎬", "1,000.5%", "Qu'est-ce qu'on a fait au Bon Dieu ?", "__init__", "a--b..c", "Œuvre æther", "Łódź", "Ḝ ḝ ṩ",
];

const QUERIES = [
  "", " ", "a", "le", "spider", "spider man", "spiderman", "man spider", "no way home", "homecoming", "l'été", "ete indien", "amelie", "poulain amelie",
  "wall e", "walle", "ça", "ca chapitre", "the", "x y", "ab cd", "abc de", "le seigneur des anneaux", "한국", "일", "ÉLYSÉE", "🎬", "a b c",
];
const TITLES = [
  "Spider-Man: No Way Home", "Spider-Man", "The Amazing Spider-Man 2", "Spiderman", "Man of Steel", "L'Été indien", "Le Fabuleux Destin d'Amélie Poulain",
  "WALL·E", "Ça", "Ça : Chapitre 2", "The", "Le Seigneur des anneaux : La Communauté de l'anneau", "한국 영화", "Élysée", "", "🎬 Ciné",
  "Un titre extrêmement long dont la longueur dépasse de beaucoup celle de la saisie, de plus de cent caractères, pour éprouver la pénalité plafonnée",
];

describe("recherche par le texte — parité", () => {
  parityCases("library/search-normalize.cases.json", [{ name: "accents, casse, ponctuation, blancs", input: { values: VALUES } }], ({ values }) =>
    values.map(normalizeSearch));
  parityCases(
    "library/search-fallback-term.cases.json",
    QUERIES.map((query): ParityInput<{ query: string }> => ({ name: `« ${query} »`, input: { query } })),
    ({ query }) => fallbackTerm(query),
  );
  parityCases(
    "library/search-scores.cases.json",
    QUERIES.map((query): ParityInput<{ candidates: string[]; query: string }> => ({ name: `« ${query} »`, input: { candidates: TITLES, query } })),
    ({ candidates, query }) => candidates.map((candidate) => ({ score: searchScore(candidate, query), matches: matchesSearch(candidate, query) })),
  );
});
