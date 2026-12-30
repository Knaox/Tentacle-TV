import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { i18n, type MediaItem, type SearchMediaItem, type SearchResponse } from "@tentacle-tv/shared";
import { SearchView } from "../../../src/redesign/screens/search/SearchView";
import type { SearchContentModel } from "../../../src/redesign/screens/search/searchViewModel";
import type { BenchData } from "../data/benchData";
import { navOf } from "../data/screenModels";
import { emptyOf, inputLabels, restOf, resultsOf, sectionsOf } from "../data/searchModels";
import { capturedResponse, catalogTitles, searchEpisodes, searchResponse } from "../data/searchResponses";
import type { BenchScene } from "./types";

/**
 * La recherche, sur les vrais titres du compte : la vraie réponse capturée
 * (« Orgueil ») et des réponses construites en filtrant les titres réels
 * (`searchResponses.ts`) — une recherche par titre (« knight »), par studio
 * (« marvel »), par personne (« keira »), partielle, en cours de frappe.
 * Les collections, que le compte n'a pas, sont des COPIES de vrais titres,
 * dites « exemple » dans le catalogue.
 */

type Variant =
  | "idle" | "typing" | "loading" | "captured" | "first" | "full" | "studio" | "person"
  | "partial" | "long" | "indexing" | "none" | "android";

interface SceneInput {
  query: string;
  response?: SearchResponse;
  episodes?: SearchMediaItem[];
  content: "idle" | "empty" | "loading" | "results";
  /** Faux : la fiche du meilleur résultat n'est pas encore lue. */
  known?: boolean;
}

const byName = (data: BenchData, name: string): MediaItem | undefined =>
  catalogTitles(data).find((item) => item.Name === name);

function inputOf(data: BenchData, variant: Variant): SceneInput {
  const captured = capturedResponse(data) ?? undefined;
  switch (variant) {
    case "idle":
      return { query: "", content: "idle" };
    case "typing":
    case "android": {
      const source = byName(data, "Spider-Man : No Way Home");
      const response = searchResponse(data, "spi", source ? { exampleCollection: { source, name: "Spider-Man — La collection", count: 5 } } : {});
      return { query: "spi", response, episodes: searchEpisodes(data, "spi"), content: "results" };
    }
    case "loading":
      return { query: "marvel", content: "loading" };
    case "captured":
      return { query: captured?.query ?? "Orgueil", response: captured, content: "results" };
    case "first":
      return { query: captured?.query ?? "Orgueil", response: captured, content: "results", known: false };
    case "full": {
      const source = byName(data, "The Dark Knight : Le Chevalier noir");
      const response = searchResponse(data, "knight", source ? { exampleCollection: { source, name: "The Dark Knight — Trilogie", count: 3 } } : {});
      return { query: "knight", response, episodes: searchEpisodes(data, "knight"), content: "results" };
    }
    case "studio":
      return { query: "marvel", response: searchResponse(data, "marvel"), episodes: searchEpisodes(data, "marvel"), content: "results" };
    case "person":
      return { query: "keira", response: searchResponse(data, "keira"), content: "results" };
    case "partial":
      return {
        query: "dragon chevalier",
        response: searchResponse(data, "dragon chevalier", { partial: true }),
        episodes: searchEpisodes(data, "dragon chevalier", true),
        content: "results",
      };
    case "long":
      return { query: "les aventuriers de l'arche perdue", content: "empty" };
    case "indexing":
      return { query: "orgueil", content: "empty", known: false };
    case "none":
      return { query: "xqzw", content: "empty" };
  }
}

function contentOf(data: BenchData, input: SceneInput): SearchContentModel {
  switch (input.content) {
    case "results":
      return resultsOf(sectionsOf(data, input.response, { episodes: input.episodes, known: input.known }));
    case "loading":
      return { kind: "loading", label: i18n.t("search:searching") };
    case "empty":
      return emptyOf(input.query, input.known !== false);
    case "idle":
      return { kind: "idle", rest: restOf(data) };
  }
}

function SearchScene({ data, variant }: { data: BenchData; variant: Variant }) {
  // La langue du banc : les textes se retraduisent quand elle change.
  const { i18n: i18next } = useTranslation();
  const lang = i18next.language;
  const input = useMemo(() => inputOf(data, variant), [data, variant]);
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const model = useMemo(() => ({ content: contentOf(data, input), labels: inputLabels(), nav: navOf(data, "Search") }), [data, input, lang]);
  const app = variant === "android";
  return <SearchView {...model} query={input.query} dictation={app ? "key" : "system"} listening={app} />;
}

const scene = (id: string, label: string, variant: Variant, focusKeys: string[]): BenchScene => ({
  id: `recherche/${id}`,
  group: "Recherche",
  label,
  focusKeys,
  settleMs: 1600,
  render: (data) => <SearchScene data={data} variant={variant} />,
});

export const SEARCH_SCENES: BenchScene[] = [
  scene("repos", "Repos (recherches récentes : exemple)", "idle", ["key:A", "search:field", "recent:0", "genre:0", "key:space"]),
  scene("saisie", "Résultats « spi » (collection : exemple)", "typing", ["key:I", "top", "person", "titles:0"]),
  scene("chargement", "La première réponse tarde", "loading", ["key:L"]),
  scene("resultats", "Résultats · vraie réponse « Orgueil »", "captured", ["top", "key:L", "titles:0"]),
  scene("premiere-seconde", "« Orgueil » avant que la fiche ne soit lue : ni résumé, ni couleur", "first", ["key:L", "top"]),
  scene("complets", "Résultats « knight » (collection : exemple)", "full", ["top", "titles:0", "titles:4", "collections:0", "people:0", "episodes:0"]),
  scene("studio", "Résultats « marvel » (studio)", "studio", ["top", "titles:3", "facets:0"]),
  scene("personne", "Une personne en tête du moteur : son titre, puis sa ligne", "person", ["person", "top", "titles:0"]),
  scene("partiel", "Réponse partielle", "partial", ["top", "facets:0"]),
  scene("longue", "Requête longue, aucun résultat", "long", ["search:field", "key:A"]),
  scene("indexation", "Rien, et l'index se construit (exemple)", "indexing", ["key:A"]),
  scene("aucun", "Aucun résultat", "none", ["key:X"]),
  scene("android", "L'app seule à écouter : touche micro", "android", ["key:mic", "key:space"]),
];
