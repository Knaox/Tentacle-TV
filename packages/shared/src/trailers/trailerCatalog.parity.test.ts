/**
 * Parité du catalogue des bandes-annonces avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/{trailer_catalog,trailer_target}.rs`) :
 * la lecture défensive d'une réponse et ce qu'une plateforme en tire
 * (`discovery.trailerCatalogRead`), le chemin de la demande
 * (`discovery.trailerCatalogPath`) — `core/parity/discovery/trailerCatalog*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { catalogRemoteTrailers, catalogTrailerTarget, type TrailerPlayable } from "../extras/trailerTarget";
import { readTrailerCatalog, trailerCatalogPath, type TrailerCatalogRequest } from "./trailerCatalog";

const ITEM = "0123456789abcdef0123456789abcdef";
const entry = (playback: unknown, over: Record<string, unknown> = {}) => ({
  scope: { kind: "movie" }, playback, name: "Bande-annonce VF", version: "localized", type: "trailer", source: "tmdb", ...over,
});
const LOCAL = entry({ kind: "jellyfin", itemId: ITEM.toUpperCase() }, { source: "local", version: "unknown", name: "" });
const YOUTUBE = entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" });
const TEASER = entry({ kind: "youtube", ytId: "a_b-c_d-e_f" }, { type: "teaser", name: "Teaser officiel", scope: { kind: "season", season: "3" } });
const DAILY = entry({ kind: "dailymotion", videoId: "x8abc12" }, { source: "allocine", scope: { kind: "series" }, version: "subtitled" });

/** Des réponses : lisibles, à moitié lisibles, illisibles. */
const VALUES: Array<[string, unknown]> = [
  ["catalogue complet", { entries: [DAILY, YOUTUBE, LOCAL, TEASER], complete: true, language: "fr" }],
  ["la locale d'abord", { entries: [LOCAL, YOUTUBE], language: "en" }],
  ["YouTube seulement", { entries: [TEASER, YOUTUBE], complete: false }],
  ["Dailymotion seulement", { entries: [DAILY], complete: "false", language: 12 }],
  ["vide", { entries: [] }],
  ["entrées écartées", {
    entries: [
      null, "texte", [YOUTUBE], 7,
      entry({ kind: "youtube", ytId: "trop-court" }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXc!" }),
      entry({ kind: "dailymotion", videoId: "x8-abc" }),
      entry({ kind: "dailymotion", videoId: "abcd" }),
      entry({ kind: "vimeo", id: "1" }),
      entry({ kind: "jellyfin", itemId: "pas-un-identifiant" }),
      entry({ kind: "jellyfin", itemId: "01234567-89ab-cdef-0123-456789abcdef" }, { source: "jellyfin" }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { scope: { kind: "season", season: 0 } }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { scope: { kind: "season", season: 2.5 } }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { scope: { kind: "season", season: "007" } }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { scope: { kind: "season", season: 999 } }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { scope: { kind: "saga" } }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { scope: null }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { name: 42 }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { version: "dubbed" }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { source: "inconnue" }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { type: "clip" }),
      entry({ kind: "youtube", ytId: "dQw4w9WgXcQ" }, { champDeDemain: true }),
    ],
    champDeDemain: 1,
  }],
  ["entrées qui ne sont pas une liste", { entries: { 0: YOUTUBE } }],
  ["objet sans entrées", { complete: true }],
  ["une liste", [YOUTUBE]],
  ["null", null],
  ["un texte", "catalogue"],
];

const PLAYABLES: TrailerPlayable[][] = [
  ["local", "youtube", "dailymotion"], ["local", "youtube"], ["youtube"], ["dailymotion"], ["local"], [],
];

const readCases: ParityInput<{ value: unknown; playable: TrailerPlayable[] }>[] = VALUES.flatMap(([name, value]) =>
  PLAYABLES.map((playable) => ({ name: `${name} — sait lire [${playable.join(", ")}]`, input: { value, playable } })));

const PATHS: Array<{ itemId?: unknown; lang?: unknown }> = [
  { itemId: ITEM }, { itemId: ITEM.toUpperCase(), lang: "fr" }, { itemId: "01234567-89AB-cdef-0123-456789abcdef", lang: "fr-CA" },
  { itemId: ITEM, lang: "zh_Hant-TW" }, { itemId: ITEM, lang: "FRA" }, { itemId: ITEM, lang: "f" }, { itemId: ITEM, lang: "fr-" },
  { itemId: ITEM, lang: "français" }, { itemId: ITEM, lang: 12 }, { itemId: ITEM, lang: "" }, { itemId: ITEM.slice(1) },
  { itemId: `${ITEM}0` }, { itemId: "0123456789abcdef0123456789abcdeg" }, { itemId: "01234567-89ab-cdef-0123456789abcdef" },
  { itemId: 12 }, { itemId: null }, {}, { itemId: "", lang: "fr" }, { itemId: `${ITEM}\n` },
];

const pathCases: ParityInput<{ itemId?: unknown; lang?: unknown }>[] = PATHS.map((input, index) => ({
  name: `demande ${index + 1}`, input,
}));

describe("catalogue des bandes-annonces — parité", () => {
  parityCases("discovery/trailerCatalogRead.cases.json", readCases, ({ value, playable }) => {
    const catalog = readTrailerCatalog(value);
    if (!catalog) return null;
    return { catalog, target: catalogTrailerTarget(catalog.entries, playable), remote: catalogRemoteTrailers(catalog.entries) };
  });
  parityCases("discovery/trailerCatalogPath.cases.json", pathCases, (request) => trailerCatalogPath(request as TrailerCatalogRequest));
});
