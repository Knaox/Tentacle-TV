import { describe, expect, it } from "vitest";
import type { SearchItemHit, SearchMediaItem, SearchPersonHit, SearchResponse } from "@tentacle-tv/shared";
import { searchPageSections, searchTopTitleId } from "./searchPage";

const hit = (id: string, type: "Movie" | "Series" | "BoxSet", score = 1): SearchItemHit => ({
  item: { Id: id, Name: id, Type: type }, match: { field: "title" }, score,
});
const person = (id: string): SearchPersonHit => ({ id, name: id, imageTag: null, roles: ["Actor"], count: 3, score: 1 });
const episode: SearchMediaItem = { Id: "e", Name: "e", Type: "Episode" };

function response(over: Partial<SearchResponse>): SearchResponse {
  return {
    query: "gr", ready: true, tookMs: 2, correction: null, partial: false, top: null,
    movies: [], series: [], collections: [], people: [], genres: [], studios: [],
    totals: { movies: 0, series: 0, collections: 0, people: 0 },
    ...over,
  };
}

const keys = (data: SearchResponse | undefined, extras = {}) => searchPageSections(data, extras).map((s) => s.key);
const idsOf = (data: SearchResponse, key: "titles" | "collections") => {
  const section = searchPageSections(data).find((s) => s.key === key);
  return section && "hits" in section ? { ids: section.hits.map((h) => h.item.Id), total: section.total } : null;
};

/** « gr » dans l'artefact : un film en tête, Cary Grant, deux autres films. */
const GR = response({
  top: { kind: "item", hit: hit("nbnw", "Movie", 9) },
  movies: [hit("charade", "Movie", 8), hit("friday", "Movie", 7)],
  people: [person("cary")],
  totals: { movies: 3, series: 0, collections: 0, people: 1 },
});

describe("la colonne des résultats", () => {
  it("le meilleur titre, la personne, puis « Films et séries » et leur compte, sans celui de la grande ligne", () => {
    expect(keys(GR)).toEqual(["top", "person", "titles"]);
    expect(idsOf(GR, "titles")).toEqual({ ids: ["charade", "friday"], total: 2 });
  });

  it("« À demander » suit les titres de la bibliothèque, le reste vient après", () => {
    const data = response({
      ...GR,
      people: [person("cary"), person("greta")],
      collections: [hit("saga", "BoxSet")],
      genres: [{ name: "Guerre", count: 4 }],
      studios: [{ name: "Granada", count: 2 }],
      totals: { movies: 3, series: 0, collections: 1, people: 2 },
    });
    expect(keys(data, { episodes: [episode], absent: true })).toEqual([
      "top", "person", "titles", "absent", "collections", "people", "episodes", "facets",
    ]);
  });

  it("une personne en tête : la grande ligne montre son meilleur titre, elle passe dessous", () => {
    const data = response({
      top: { kind: "person", hit: person("cary") },
      movies: [hit("charade", "Movie", 5)],
      series: [hit("serie", "Series", 8)],
      totals: { movies: 1, series: 1, collections: 0, people: 1 },
    });
    const [top, line, titles] = searchPageSections(data);
    expect(top).toMatchObject({ key: "top", hit: { item: { Id: "serie" } } });
    expect(line).toMatchObject({ key: "person", person: { id: "cary" } });
    expect(titles).toMatchObject({ key: "titles", total: 1 });
    expect(searchTopTitleId(data)).toBe("serie");
  });

  it("films et séries se mêlent au classement du moteur, l'ordre reçu à égalité", () => {
    const data = response({
      top: { kind: "item", hit: hit("m0", "Movie", 9) },
      movies: [hit("m1", "Movie", 7), hit("m2", "Movie", 3)],
      series: [hit("s1", "Series", 8), hit("s2", "Series", 3)],
      totals: { movies: 3, series: 2, collections: 0, people: 0 },
    });
    expect(idsOf(data, "titles")).toEqual({ ids: ["s1", "m1", "m2", "s2"], total: 4 });
  });

  it("une collection en tête ne retire rien au compte des films et séries, mais au sien", () => {
    const data = response({
      top: { kind: "item", hit: hit("saga", "BoxSet", 9) },
      movies: [hit("m1", "Movie")],
      collections: [hit("autre", "BoxSet")],
      totals: { movies: 1, series: 0, collections: 2, people: 0 },
    });
    expect(idsOf(data, "titles")).toEqual({ ids: ["m1"], total: 1 });
    expect(idsOf(data, "collections")).toEqual({ ids: ["autre"], total: 1 });
  });

  it("le compte dit tout ce qui répond, pas seulement ce que la réponse porte", () => {
    const data = response({ ...GR, totals: { movies: 40, series: 6, collections: 0, people: 1 } });
    expect(idsOf(data, "titles")?.total).toBe(45);
  });

  it("aucun titre : la personne ouvre la page ; rien du tout : aucune rangée", () => {
    expect(keys(response({ top: { kind: "person", hit: person("cary") } }))).toEqual(["person"]);
    expect(keys(response({}))).toEqual([]);
    expect(searchTopTitleId(response({}))).toBeNull();
  });

  it("le moteur muet : ce qui se cherche à part reste atteignable", () => {
    expect(keys(undefined, { episodes: [episode], absent: true })).toEqual(["absent", "episodes"]);
    expect(searchTopTitleId(undefined)).toBeNull();
  });
});
