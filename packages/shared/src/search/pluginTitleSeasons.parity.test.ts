/**
 * Parité des SAISONS d'une série et des saisons manquantes (routes `seasons`
 * et `gaps` du contrat `titles`) avec le cœur Rust
 * (`core/crates/tentacle-core/src/extensions/title_seasons.rs`) — cas communs
 * `core/parity/extensions/*.cases.json`, posés par la porte.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { TitleKey, TitleProvider } from "./pluginTitles";
import { readTitleSeasons, titleSeasonsUrl, type TitleSeason } from "./pluginTitleSeasons";
import { readTitleGaps, requestableGaps, seriesTitleKey, titleGapsUrl } from "./pluginTitleGaps";

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

const FULL_PROVIDER: TitleProvider = {
  pluginId: "guet", statePath: "/titles/state", requestPath: "/titles/request", accessPath: "/titles/access",
  minePath: "/titles/mine", seasonsPath: "/titles/seasons", gapsPath: "/titles/gaps",
};
const BARE_PROVIDER: TitleProvider = {
  pluginId: "atlas des titres", statePath: "/state", requestPath: null, accessPath: null, minePath: null,
  seasonsPath: null, gapsPath: null,
};

const SEASONS: unknown[] = [
  { number: 1, name: "Saison 1", episodeCount: 10, badge: { label: "Disponible", tone: "success" }, requestable: false },
  { number: 2, name: "  ", episodeCount: 8, requestable: true },
  { number: 0, name: "Épisodes spéciaux", episodeCount: 0, requestable: "true" },
  { number: 3, episodeCount: -1, badge: { label: "Demandée", tone: "étrange" } },
  { number: 4, episodeCount: 7.5, badge: { label: "" } },
  { number: 1, name: "Doublon", requestable: true },
  { number: 1000 }, { number: -1 }, { number: 2.5 }, { number: "5" }, {}, null, "saison", [6],
  { number: 999, name: "n".repeat(100), requestable: true },
];

const item = (Type: string, ProviderIds?: Record<string, unknown> | null) => ({ Type, ProviderIds });

describe("saisons des extensions — parité", () => {
  parityCases(
    "extensions/titleSeasonsUrl.cases.json",
    named([
      { provider: FULL_PROVIDER, key: "tv:1399", lang: "fr" }, { provider: FULL_PROVIDER, key: "movie:603", lang: "fr" },
      { provider: BARE_PROVIDER, key: "tv:1399", lang: "fr" }, { provider: FULL_PROVIDER, key: "tv:x", lang: "en" },
    ]),
    ({ provider, key, lang }) => titleSeasonsUrl(provider, key as TitleKey, lang),
  );
  parityCases(
    "extensions/readTitleSeasons.cases.json",
    named<{ raw: unknown }>([
      { raw: { seasons: SEASONS } },
      ...SEASONS.map((season) => ({ raw: { seasons: [season] } })),
      { raw: { ok: false, message: "  Le catalogue ne répond pas.  " } },
      { raw: { ok: false } }, { raw: { ok: false, message: 4, seasons: [SEASONS[0]] } }, { raw: { ok: true, message: "ignoré" } },
      { raw: { seasons: "1,2" } }, { raw: null }, { raw: [] }, { raw: "x" },
      { raw: { seasons: Array.from({ length: 130 }, (_, number) => ({ number })) } },
    ]),
    ({ raw }) => readTitleSeasons(raw),
  );
  parityCases(
    "extensions/titleGapsUrl.cases.json",
    named<{ provider: typeof FULL_PROVIDER; keys: string[]; lang: string }>([
      { provider: FULL_PROVIDER, keys: ["tv:1399", "movie:603", "tv:1396"], lang: "fr" },
      { provider: FULL_PROVIDER, keys: ["movie:603"], lang: "fr" }, { provider: FULL_PROVIDER, keys: [], lang: "fr" },
      { provider: BARE_PROVIDER, keys: ["tv:1399"], lang: "en" }, { provider: FULL_PROVIDER, keys: ["tv:1", "série"], lang: "en" },
    ]),
    ({ provider, keys, lang }) => titleGapsUrl(provider, keys as TitleKey[], lang),
  );
  parityCases(
    "extensions/readTitleGaps.cases.json",
    named<{ raw: unknown; keys: string[] }>([
      { raw: { items: { "tv:1399": { seasons: SEASONS }, "tv:1396": { seasons: [] }, "tv:5": { seasons: [SEASONS[1]] } } }, keys: ["tv:1399", "tv:1396"] },
      { raw: { items: { "tv:1399": { seasons: "x" }, "tv:1396": null, "tv:7": [SEASONS[0]] } }, keys: ["tv:1399", "tv:1396", "tv:7"] },
      { raw: { items: [{ seasons: SEASONS }] }, keys: ["tv:1399"] },
      { raw: { items: { "tv:1399": { seasons: [null, {}, { number: "1" }] } } }, keys: ["tv:1399"] },
      { raw: null, keys: ["tv:1399"] }, { raw: {}, keys: ["tv:1399"] },
      { raw: { items: { "tv:1399": { seasons: [SEASONS[1]] } } }, keys: [] },
    ]),
    ({ raw, keys }) => Object.fromEntries(readTitleGaps(raw, keys as TitleKey[])),
  );
  parityCases(
    "extensions/requestableGaps.cases.json",
    named<{ seasons: TitleSeason[] }>([
      { seasons: [] },
      { seasons: [
        { number: 1, name: null, episodeCount: 10, badge: null, requestable: false },
        { number: 2, name: "Saison 2", episodeCount: null, badge: { label: "Libre", tone: "neutral" }, requestable: true },
        { number: 3, name: null, episodeCount: 4, badge: null, requestable: true },
      ] },
    ]),
    ({ seasons }) => requestableGaps(seasons),
  );
  parityCases(
    "extensions/seriesTitleKey.cases.json",
    named([
      item("Series", { Tmdb: "1399" }), item("Series", { tmdb: "1396" }), item("Series", { Tmdb: "1399", tmdb: "1" }),
      item("Movie", { Tmdb: "603" }), item("Series", { Tmdb: "0" }), item("Series", { Tmdb: "12345678901" }),
      item("Series", { Tmdb: 1399 }), item("Series", { Imdb: "tt0944947" }), item("Series", null), item("Series"),
      item("Series", { Tmdb: " 1399" }), item("series", { Tmdb: "1399" }),
    ].map((entry) => ({ item: entry }))),
    ({ item: entry }) => seriesTitleKey(entry as Parameters<typeof seriesTitleKey>[0]),
  );
});
