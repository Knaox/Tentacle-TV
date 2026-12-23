/**
 * Parité du contrat `titles` des extensions avec le cœur Rust
 * (`core/crates/tentacle-core/src/extensions/titles.rs`, `title_state.rs`) —
 * cas communs `core/parity/extensions/*.cases.json`, un fichier par règle,
 * posés au cœur PAR LA PORTE (`extensions.<règle>`).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  parseTitleKey, readTitleRequestOutcome, readTitleState, readTitleStates, titleKey, titleMediaType, titleProvider,
  titleRequestUrl, titleStateUrl, type TitleKey, type TitleMediaType, type TitleProvider, type TitlesPlugin,
} from "./pluginTitles";
import { isTitleOrigin, titleRequestBody, type TitleRequestOrigin } from "./pluginTitleOrigin";

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

const FULL_PROVIDER: TitleProvider = {
  pluginId: "guet", statePath: "/titles/state", requestPath: "/titles/request", accessPath: "/titles/access",
  minePath: "/titles/mine", seasonsPath: "/titles/seasons", gapsPath: "/titles/gaps",
};
const BARE_PROVIDER: TitleProvider = {
  pluginId: "atlas des titres", statePath: "/state", requestPath: null, accessPath: null, minePath: null,
  seasonsPath: null, gapsPath: null,
};

const PLUGIN_LISTS: unknown[][] = [
  [],
  [{ pluginId: "guet", configEnabled: true, titles: { state: "/titles/state" } }],
  [{ pluginId: "guet", configEnabled: true, titles: { state: "/titles/state", request: "/titles/request", access: "/a", mine: "/m", seasons: "/s", gaps: "/g" } }],
  [{ pluginId: "guet", configEnabled: false, titles: { state: "/titles/state" } }],
  [{ pluginId: "guet", titles: { state: "/titles/state" } }],
  [{ pluginId: "guet", configEnabled: "true", titles: { state: "/titles/state" } }],
  [{ pluginId: "guet", configEnabled: true }],
  [{ pluginId: "guet", configEnabled: true, titles: null }],
  [{ pluginId: "guet", configEnabled: true, titles: { state: "titles/state" } }],
  [{ pluginId: "guet", configEnabled: true, titles: { state: "/a//b" } }],
  [{ pluginId: "guet", configEnabled: true, titles: { state: "/a?b=1" } }],
  [{ pluginId: "guet", configEnabled: true, titles: { state: `/${"a".repeat(101)}` } }],
  [{ pluginId: "guet", configEnabled: true, titles: { state: `/${"a".repeat(100)}` } }],
  [{ pluginId: "guet", configEnabled: true, titles: { state: "/ok", request: "//x", access: 4, mine: "/é", seasons: "", gaps: "/g/" } }],
  [{ pluginId: "muet", configEnabled: true, titles: { state: 7 } }, { pluginId: "second", configEnabled: true, titles: { state: "/s", request: "/r" } }],
  [{ pluginId: "premier", configEnabled: true, titles: { state: "/un" } }, { pluginId: "second", configEnabled: true, titles: { state: "/deux" } }],
  [{ pluginId: "guet", configEnabled: true, titles: "state" }],
  [{ pluginId: "guet", configEnabled: true, titles: ["/titles/state"] }],
];

const STATES: unknown[] = [
  null, undefined, 4, "état", [], {},
  { badge: { label: "Demandé", tone: "info" } },
  { badge: { label: "  En route  ", tone: "success" }, request: null },
  { badge: { label: "Bloqué", tone: "danger" } },
  { badge: { label: "Sans ton" } },
  { badge: { label: "", tone: "info" } },
  { badge: { label: "   " } },
  { badge: { label: 12 } },
  { badge: "Demandé" },
  { badge: ["Demandé"] },
  { badge: { label: "x".repeat(60), tone: "warning" } },
  { request: { mode: "direct", label: "Demander" } },
  { request: { mode: "direct", label: "Demander", href: "/guet/movie/603" } },
  { request: { mode: "open", label: "Choisir les saisons", href: "/guet/tv/1399" } },
  { request: { mode: "open", label: "Choisir les saisons" } },
  { request: { mode: "open", label: "Choisir", href: "//ailleurs.test/x" } },
  { request: { mode: "open", label: "Choisir", href: "https://ailleurs.test/x" } },
  { request: { mode: "open", label: "Choisir", href: `/${"a".repeat(300)}` } },
  { request: { mode: "open", label: "Choisir", href: `/${"a".repeat(299)}` } },
  { request: { mode: "later", label: "Plus tard" } },
  { request: { mode: "direct", label: "   " } },
  { request: { mode: "direct", label: "y".repeat(80) } },
  { request: { mode: "direct" } },
  { badge: { label: "Demandé", tone: "neutral" }, request: { mode: "direct", label: "Demander" }, page: { label: "Voir dans le catalogue", href: "/guet/movie/603" }, overview: "  Un résumé en deux phrases. La seconde.  " },
  { page: { label: "Voir", href: "ailleurs" } },
  { page: { label: "", href: "/guet/movie/603" } },
  { page: "/guet/movie/603" },
  { overview: "é".repeat(800) },
  { overview: 12 },
  { overview: "   " },
];

const OUTCOMES: unknown[] = [
  null, undefined, "ok", [], {},
  { ok: true },
  { ok: false, message: "  Quota atteint.  " },
  { ok: true, message: 4, state: { badge: { label: "Demandé", tone: "info" }, request: null } },
  { ok: "true" },
  { ok: 1 },
  { href: "/guet/tv/1399" },
  { href: "/guet/tv/1399", ok: false },
  { href: "//ailleurs.test", ok: true, message: "m".repeat(260) },
  { href: "https://ailleurs.test" },
  { ok: true, state: "illisible" },
  { ok: false, state: {} },
];

const KEYS: TitleKey[] = ["movie:603", "tv:1399", "movie:11"];

describe("contrat `titles` des extensions — parité", () => {
  parityCases(
    "extensions/titleKey.cases.json",
    named<{ mediaType: TitleMediaType; tmdbId: number }>([
      { mediaType: "movie", tmdbId: 603 }, { mediaType: "tv", tmdbId: 1399 }, { mediaType: "movie", tmdbId: 1 },
      { mediaType: "tv", tmdbId: 9999999999 },
    ]),
    ({ mediaType, tmdbId }) => titleKey(mediaType, tmdbId),
  );
  parityCases(
    "extensions/titleMediaType.cases.json",
    named([{ kind: "movie" }, { kind: "series" }, { kind: "tv" }, { kind: "Movie" }, { kind: "" }]),
    ({ kind }) => titleMediaType(kind),
  );
  parityCases(
    "extensions/parseTitleKey.cases.json",
    named([
      "movie:603", "tv:1399", "tv:9999999999", "movie:12345678901", "movie:0", "movie:01", "movie:", ":603", "series:603",
      "MOVIE:603", "tv:1:2", "tv:1 ", " tv:1", "tv:1\n", "tv:١٢", "tv:1.5", "tv:-1", "tv:1e3", "", "movie603",
    ].map((key) => ({ key }))),
    ({ key }) => parseTitleKey(key),
  );
  parityCases(
    "extensions/titleProvider.cases.json",
    named(PLUGIN_LISTS.map((plugins) => ({ plugins }))),
    ({ plugins }) => titleProvider(plugins as TitlesPlugin[]),
  );
  parityCases(
    "extensions/titleStateUrl.cases.json",
    named([
      { provider: FULL_PROVIDER, keys: KEYS, lang: "fr" },
      { provider: BARE_PROVIDER, keys: ["tv:1399"] as TitleKey[], lang: "en" },
      { provider: FULL_PROVIDER, keys: [] as TitleKey[], lang: "pt-BR" },
      { provider: { ...FULL_PROVIDER, pluginId: "à/côté?&" }, keys: KEYS, lang: "fr CA" },
    ]),
    ({ provider, keys, lang }) => titleStateUrl(provider, keys, lang),
  );
  parityCases(
    "extensions/titleRequestUrl.cases.json",
    named([{ provider: FULL_PROVIDER }, { provider: BARE_PROVIDER }, { provider: { ...FULL_PROVIDER, pluginId: "a b" } }]),
    ({ provider }) => titleRequestUrl(provider),
  );
  parityCases(
    "extensions/readTitleState.cases.json",
    named(STATES.map((raw) => ({ raw }))),
    ({ raw }) => readTitleState(raw),
  );
  parityCases(
    "extensions/readTitleStates.cases.json",
    named<{ raw: unknown; keys: TitleKey[] }>([
      { raw: { items: { "movie:603": STATES[6], "tv:1399": STATES[18], "movie:9": STATES[16] } }, keys: KEYS },
      { raw: { items: { "movie:603": null, "tv:1399": "x", "movie:11": {} } }, keys: KEYS },
      { raw: { items: [STATES[6]] }, keys: KEYS },
      { raw: { items: null }, keys: KEYS },
      { raw: null, keys: KEYS },
      { raw: "items", keys: KEYS },
      { raw: { items: { "movie:603": STATES[28] } }, keys: ["movie:603", "movie:603"] },
      { raw: { items: { "movie:603": STATES[6] } }, keys: [] },
    ]),
    ({ raw, keys }) => Object.fromEntries(readTitleStates(raw, keys)),
  );
  parityCases(
    "extensions/readTitleRequestOutcome.cases.json",
    named(OUTCOMES.map((raw) => ({ raw }))),
    ({ raw }) => readTitleRequestOutcome(raw),
  );
  parityCases(
    "extensions/titleRequestBody.cases.json",
    named<{ key: string; lang: string; seasons?: number[]; origin?: TitleRequestOrigin | null }>([
      { key: "movie:603", lang: "fr" },
      { key: "tv:1399", lang: "en", seasons: [1, 2] },
      { key: "tv:1399", lang: "fr", seasons: [3], origin: { origin: "tv", platform: "appletv" } },
      { key: "movie:603", lang: "fr", origin: { origin: "tv", platform: "androidtv" } },
      { key: "movie:603", lang: "fr", origin: null },
      { key: "film:603", lang: "fr" },
    ]),
    ({ key, lang, seasons, origin }) => {
      // Les champs que les clients d'aujourd'hui passent (`useTitleState`, `useTitleSeasons`).
      const parsed = parseTitleKey(key);
      if (!parsed) return null;
      return JSON.parse(titleRequestBody(seasons ? { ...parsed, lang, seasons } : { ...parsed, lang }, origin)) as unknown;
    },
  );
  parityCases(
    "extensions/isTitleOrigin.cases.json",
    named([{ value: "tv" }, { value: "TV" }, { value: "web" }, { value: null }, { value: 4 }, { value: ["tv"] }, { value: "" }]),
    ({ value }) => isTitleOrigin(value),
  );
});
