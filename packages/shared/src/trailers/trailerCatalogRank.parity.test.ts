/**
 * Parité des RÈGLES du catalogue des bandes-annonces avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/trailer_rank.rs`) : l'ordre des
 * portées, la version d'une vidéo, la version de ce qu'on entend, le rang —
 * `core/parity/discovery/trailerRank*.cases.json`. En connexion directe, c'est
 * le cœur qui range ce que Jellyfin sait.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { TrailerEntry, TrailerScope, TrailerVersion } from "./trailerCatalog";
import { catalogScopes, playedTrailerVersion, rankCatalogEntries, trailerVersionOf, type CatalogTarget } from "./trailerCatalogRank";

const TARGETS: CatalogTarget[] = [
  { kind: "movie" }, { kind: "series", seasons: [] }, { kind: "series", seasons: [3, 1, 2, 2, 0] },
  { kind: "season", season: 2, seasons: [1, 2, 3, 4] }, { kind: "season", season: 1, seasons: [1, 2] },
  { kind: "season", season: 4, seasons: [1, 2, 3, 4] }, { kind: "season", season: 0, seasons: [0, 1, 2] },
  { kind: "season", season: 7, seasons: [1, 2] }, { kind: "season", season: 2.5, seasons: [1, 2, 3] },
  { kind: "season", season: 2, seasons: [] }, { kind: "series", seasons: [1.5, -1, 12] },
];
const scopeCases: ParityInput<CatalogTarget>[] = TARGETS.map((input, index) => ({ name: `fiche ${index + 1}`, input }));

interface VersionInput { name?: string; tagged?: string | null; lang?: string | null }
const VERSIONS: VersionInput[] = [
  { name: "Bande-annonce VF", lang: "fr" }, { name: "Bande-annonce VOST", lang: "fr" }, { name: "Bande-annonce VOST", lang: "en" },
  { name: "Official Trailer", lang: "fr" }, { name: "Official Trailer", lang: "en" }, { name: "Official Trailer", tagged: "en", lang: "fr" },
  { name: "Bande-annonce", tagged: "fr", lang: "fr-FR" }, { name: "Trailer subtitled", lang: "de" }, { name: "Trailer subtitled", tagged: "fr", lang: "de" },
  { name: "Bande-annonce VO", tagged: "fr", lang: "fr" }, { name: "Bande-annonce VO", lang: "fr" }, { lang: "fr" }, { name: "Trailer" },
  { name: "Trailer", lang: null, tagged: null }, { name: "Trailer", tagged: "", lang: "fr" }, { name: "Teaser", lang: "fr-FR" },
];
const versionCases: ParityInput<VersionInput>[] = VERSIONS.map((input, index) => ({ name: `vidéo ${index + 1}`, input }));

interface PlayedInput { claimed: TrailerVersion; audioLang?: string; lang?: string | null }
const CLAIMED: TrailerVersion[] = ["localized", "subtitled", "original", "unknown"];
const HEARD: Array<[string | undefined, string | null | undefined]> = [
  [undefined, "fr"], ["fr-FR", "fr"], ["en", "fr"], ["en-US", "fr-FR"], ["FR", "fr"], ["fr", undefined], ["fr", ""], ["en", null], ["", "fr"],
];
const playedCases: ParityInput<PlayedInput>[] = CLAIMED.flatMap((claimed) => HEARD.map(([audioLang, lang], rank) => ({
  name: `${claimed} — piste ${rank + 1}`,
  input: { claimed, ...(audioLang === undefined ? {} : { audioLang }), ...(lang === undefined ? {} : { lang }) },
})));

const MOVIE: TrailerScope = { kind: "movie" };
const SERIES: TrailerScope = { kind: "series" };
const season = (n: number): TrailerScope => ({ kind: "season", season: n });
let made = 0;
/** Une entrée : sa portée, sa source, sa version, son type, son libellé — et une vidéo à elle (ou `key`). */
function entry(scope: TrailerScope, source: TrailerEntry["source"], version: TrailerVersion, type: "trailer" | "teaser" = "trailer", name = "", key?: string): TrailerEntry {
  made += 1;
  const id = key ?? `v${String(made).padStart(10, "0")}`;
  const playback: TrailerEntry["playback"] = source === "local"
    ? { kind: "jellyfin", itemId: id.padEnd(32, "0") }
    : source === "allocine" ? { kind: "dailymotion", videoId: id.slice(0, 9) } : { kind: "youtube", ytId: id };
  return { scope, playback, name, version, type, source };
}

interface RankInput { entries: TrailerEntry[]; scopes: TrailerScope[]; limit?: number }
const FILM: TrailerEntry[] = [
  entry(MOVIE, "jellyfin", "original", "trailer", "Official Trailer"), entry(MOVIE, "tmdb", "subtitled", "trailer", "Bande-annonce VOST"),
  entry(MOVIE, "tmdb", "localized", "teaser", "Teaser VF"), entry(MOVIE, "tmdb", "localized", "trailer", "Bande-annonce 2 VF"),
  entry(MOVIE, "tmdb", "localized", "trailer", "Bande-annonce VF"), entry(MOVIE, "allocine", "localized", "trailer", "Bande-annonce VF"),
  entry(MOVIE, "allocine", "original", "trailer", "Bande-annonce VO"), entry(MOVIE, "local", "unknown", "teaser", "Teaser"),
  entry(MOVIE, "local", "unknown", "trailer", "Le Film-trailer"), entry(MOVIE, "jellyfin", "unknown", "trailer", ""),
  entry(SERIES, "tmdb", "localized", "trailer", "Hors portée"), entry(MOVIE, "seerr", "localized", "trailer", "Finale", "v0000000004"),
];
const SERIE: TrailerEntry[] = [
  entry(season(3), "tmdb", "original", "trailer", "Season 3 Trailer"), entry(season(2), "tmdb", "original", "trailer", "Season 2 Trailer"),
  entry(season(1), "tmdb", "localized", "trailer", "Saison 1 VF"), entry(SERIES, "tmdb", "localized", "trailer", "Série VF"),
  entry(SERIES, "local", "unknown", "trailer", "Série"), entry(season(2), "jellyfin", "subtitled", "teaser", "Teaser VOST"),
  entry(season(3), "local", "unknown", "trailer", "Saison 3"), entry(season(4), "tmdb", "localized", "trailer", "Saison 4 VF"),
];
const rankCases: ParityInput<RankInput>[] = [
  { name: "film — toutes les sources", input: { entries: FILM, scopes: catalogScopes({ kind: "movie" }) } },
  { name: "film — trois au plus", input: { entries: FILM, scopes: catalogScopes({ kind: "movie" }), limit: 3 } },
  { name: "film — à l'envers", input: { entries: [...FILM].reverse(), scopes: catalogScopes({ kind: "movie" }) } },
  { name: "série", input: { entries: SERIE, scopes: catalogScopes({ kind: "series", seasons: [1, 2, 3, 4] }) } },
  { name: "épisode de la saison 2", input: { entries: SERIE, scopes: catalogScopes({ kind: "season", season: 2, seasons: [1, 2, 3, 4] }) } },
  { name: "épisode de la saison 4", input: { entries: [...SERIE].reverse(), scopes: catalogScopes({ kind: "season", season: 4, seasons: [1, 2, 3, 4] }) } },
  { name: "épisode de la saison 1", input: { entries: SERIE, scopes: catalogScopes({ kind: "season", season: 1, seasons: [1, 2, 3] }) } },
  { name: "aucune portée", input: { entries: SERIE, scopes: [] } },
  { name: "aucune entrée", input: { entries: [], scopes: catalogScopes({ kind: "movie" }) } },
  { name: "une portée dite deux fois", input: { entries: SERIE, scopes: [season(2), SERIES, season(2), season(3)] } },
];

describe("règles du catalogue des bandes-annonces — parité", () => {
  parityCases("discovery/trailerRankScopes.cases.json", scopeCases, (target) => catalogScopes(target));
  parityCases("discovery/trailerRankVersion.cases.json", versionCases, ({ name, tagged, lang }) => trailerVersionOf({ name, lang: tagged }, lang));
  parityCases("discovery/trailerRankPlayed.cases.json", playedCases, ({ claimed, audioLang, lang }) =>
    playedTrailerVersion(claimed, audioLang === undefined ? null : { content: "original", lang: audioLang }, lang));
  parityCases("discovery/trailerRankEntries.cases.json", rankCases, ({ entries, scopes, limit }) => rankCatalogEntries(entries, scopes, limit));
});
