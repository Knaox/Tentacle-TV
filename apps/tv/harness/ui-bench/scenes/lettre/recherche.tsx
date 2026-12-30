import type { SearchPersonHit, SearchResponse } from "@tentacle-tv/shared";
import { SearchView } from "../../../../src/redesign/screens/search/SearchView";
import type { SearchContentModel } from "../../../../src/redesign/screens/search/searchViewModel";
import { ActionSheetView } from "../../../../src/redesign/screens/sheet/ActionSheetView";
import { DEMO, DEMO_LISTS, demoItem } from "../../data/demo/demoData";
import { demoNav } from "../../data/demo/demoNav";
import { inputLabels, resultsOf, restWith, sectionsOf } from "../../data/searchModels";
import { asSearchItem } from "../../data/searchResponses";
import { librarySheet } from "../../data/sheetModels";
import type { BenchScene } from "../types";
import { ACCUEIL } from "./accueil";
import { lettre } from "./lettreScene";

/** Les pages 25, 26, 37 : la recherche au repos, ses résultats, et le volet de « Maintenir OK ». */

const RECENTS = ["Caminandes", "Cary Grant", "science-fiction"];
const GENRES = ["Animation", "Science-fiction", "Thriller", "Comédie", "Fantastique", "Romance", "Horreur", "Western"];

const CARY: SearchPersonHit = { id: "person-Cary Grant", name: "Cary Grant", imageTag: null, roles: ["Actor"], count: 3, score: 5 };
const hit = (id: string, score: number) => ({ item: asSearchItem(demoItem(id)), match: { field: "people" as const, value: CARY.name, role: "Actor" }, score });

/** Ce que répondrait le moteur à « gr » sur les titres de l'artefact : les trois films de Cary Grant. */
const GR: SearchResponse = {
  query: "gr", ready: true, tookMs: 2, correction: null, partial: false,
  top: { kind: "item", hit: hit("nbnw", 9) },
  movies: [hit("charade", 8), hit("friday", 7)],
  series: [], collections: [], people: [CARY], genres: [], studios: [],
  totals: { movies: 3, series: 0, collections: 0, people: 1 },
};

const Search = ({ query, content }: { query: string; content: SearchContentModel }) => (
  <SearchView nav={demoNav("Search")} query={query} content={content} labels={inputLabels()} dictation="system" />
);

/** Le volet d'un titre de l'artefact, posé sur l'Accueil (`panneau`). */
function Sheet({ id }: { id: string }) {
  const { header, actions, rating } = librarySheet(DEMO, demoItem(id), "poster");
  return (
    <>
      {ACCUEIL[0].render(DEMO)}
      <ActionSheetView header={header} actions={actions} rating={rating} />
    </>
  );
}

export const RECHERCHE: BenchScene[] = [
  lettre("recherche", "Recherche, au repos", { focus: "key:G", render: () => <Search query="" content={{ kind: "idle", rest: restWith(RECENTS, GENRES) }} /> }),
  lettre("recherche-resultats", "Recherche, les résultats", {
    focus: ["top", "person", "titles:0"],
    titles: ["nbnw", "charade", "friday"],
    render: () => <Search query="gr" content={resultsOf(sectionsOf(DEMO, GR))} />,
  }),
  lettre("panneau", "Maintenir OK : le volet", { focus: ["sheet:scale:5", "sheet:action:play", "sheet:scale:remove"], titles: DEMO_LISTS.resume, render: () => <Sheet id="spring" /> }),
];
