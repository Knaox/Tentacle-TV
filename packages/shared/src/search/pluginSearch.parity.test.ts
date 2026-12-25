/**
 * Parité du contrat `search` des extensions avec le cœur Rust
 * (`core/crates/tentacle-core/src/extensions/search.rs`, `search_read.rs`) —
 * cas communs `core/parity/extensions/*.cases.json`, un fichier par règle,
 * posés au cœur PAR LA PORTE (`extensions.<règle>`).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  collectionProviderUrl, personProviderUrl, providerAccepts, providerUrl, readExternalResponse, searchProviders,
  shortPluginName, withoutLibraryTwins, type ExternalKind, type ExternalSearchItem, type SearchProvider,
  type SearchablePlugin,
} from "./pluginSearch";

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

const PROVIDER: SearchProvider = {
  pluginId: "guet", path: "/search", personPath: "/search/person", collectionPath: "/search/collection",
  types: null, label: "Hors bibliothèque", source: "Guet",
};
const MOVIES_ONLY: SearchProvider = {
  pluginId: "atlas & co", path: "/find", personPath: null, types: ["movie"], label: "Ailleurs", source: "Atlas",
};

const PLUGIN_LISTS: unknown[][] = [
  [],
  [{ pluginId: "guet", name: "Guet — catalogue (unofficial)", configEnabled: true, search: { path: "/search" } }],
  [{ pluginId: "guet", name: "Guet", configEnabled: true, search: { path: "/search", person: "/p", collection: "/c", types: ["movie", "series", "music"], labels: { fr: "Hors bibliothèque", en: "Beyond the library" } } }],
  [{ pluginId: "guet", name: "Guet", configEnabled: true, search: { path: "/search", types: ["music"], labels: { en: "Beyond" } } }],
  [{ pluginId: "guet", name: "Guet", configEnabled: true, search: { path: "/search", types: "movie", labels: { de: "Draußen" } } }],
  [{ pluginId: "guet", name: "Guet", configEnabled: false, search: { path: "/search" } }],
  [{ pluginId: "guet", name: "Guet", search: { path: "/search" } }],
  [{ pluginId: "guet", name: "Guet", configEnabled: true }],
  [{ pluginId: "guet", name: "Guet", configEnabled: true, search: { path: "search" } }],
  [{ pluginId: "guet", name: "Guet", configEnabled: true, search: { path: "/a//b" } }],
  [{ pluginId: "guet", name: "Guet", configEnabled: true, search: { path: "/s", person: "//x", collection: 4 } }],
  [
    { pluginId: "un", name: "Un - premier", configEnabled: true, search: { path: "/a", types: ["series"] } },
    { pluginId: "muet", name: "Muet", configEnabled: true, search: { path: 3 } },
    { pluginId: "deux", name: "  Deux  ", configEnabled: true, search: { path: "/b", labels: { fr: "Deux" } } },
  ],
];

const ITEMS: unknown[] = [
  { id: "movie-603", kind: "movie", title: "Matrix", year: 1999, subtitle: "Film · 1999", imageUrl: "https://image.test/m.jpg", href: "/guet/movie/603", badge: { label: "Demandé", tone: "info" }, tmdbId: 603 },
  { id: "tv-1399", kind: "series", title: "  Une série  ", href: "/guet/tv/1399" },
  { id: "x", kind: "saga", title: "Type inconnu", href: "/guet/x", year: "1999", tmdbId: "603" },
  { id: "movie-603", title: "Doublon", href: "/guet/movie/603" },
  { id: "y", title: "Année à virgule", href: "/guet/y", year: 1999.5, tmdbId: 6.5 },
  { id: "z", title: "Identifiant nul", href: "/guet/z", tmdbId: 0 },
  { id: "w", title: "Identifiant négatif", href: "/guet/w", tmdbId: -3, badge: { label: "Prêt", tone: "danger" } },
  { id: "v", title: "Image d'ailleurs", href: "/guet/v", imageUrl: "data:image/png;base64,AAAA", badge: { label: "  " } },
  { id: "u", title: "Lien externe", href: "https://ailleurs.test" },
  { id: "t", title: "Lien double", href: "//ailleurs.test" },
  { id: "", title: "Sans identifiant", href: "/guet/s" },
  { id: 12, title: "Identifiant nombre", href: "/guet/n" },
  { id: "r", title: "   ", href: "/guet/r" },
  { id: "q", href: "/guet/q" },
  { id: `${"i".repeat(120)}`, title: "t".repeat(220), subtitle: "s".repeat(130), href: "/guet/long" },
  null, "résultat", [], 4,
];

const item = (id: string, title: string, year: number | null): ExternalSearchItem => ({
  id, kind: "movie", title, year, subtitle: null, imageUrl: null, href: `/guet/${id}`, badge: null,
});

describe("contrat `search` des extensions — parité", () => {
  parityCases(
    "extensions/shortPluginName.cases.json",
    named([
      "Guet — catalogue (unofficial)", "Guet - catalogue – suite", "Demi-mot", "  — sans nom", " Guet –\tcatalogue", "",
      "Guet—collé", "Guet -collé", "Guet\n-\nligne", "  Espaces  ",
    ].map((name) => ({ name }))),
    ({ name }) => shortPluginName(name),
  );
  parityCases(
    "extensions/searchProviders.cases.json",
    named([
      ...PLUGIN_LISTS.map((plugins) => ({ plugins, lang: "fr", fallbackLabel: "Ailleurs" })),
      { plugins: PLUGIN_LISTS[2], lang: "en", fallbackLabel: "Elsewhere" },
      { plugins: PLUGIN_LISTS[2], lang: "es", fallbackLabel: "Fuera" },
      { plugins: PLUGIN_LISTS[4], lang: "fr", fallbackLabel: "Ailleurs" },
    ]),
    ({ plugins, lang, fallbackLabel }) => searchProviders(plugins as SearchablePlugin[], lang, fallbackLabel),
  );
  parityCases(
    "extensions/providerAccepts.cases.json",
    named<{ provider: SearchProvider; kind: ExternalKind | null }>([
      { provider: PROVIDER, kind: null }, { provider: PROVIDER, kind: "series" }, { provider: MOVIES_ONLY, kind: null },
      { provider: MOVIES_ONLY, kind: "movie" }, { provider: MOVIES_ONLY, kind: "series" },
    ]),
    ({ provider, kind }) => providerAccepts(provider, kind),
  );
  parityCases(
    "extensions/providerUrl.cases.json",
    named<{ provider: SearchProvider; query: string; lang: string; limit: number; kind: ExternalKind | null }>([
      { provider: PROVIDER, query: "dune", lang: "fr", limit: 8, kind: null },
      { provider: PROVIDER, query: "l'été en *pente* douce ~ é", lang: "fr", limit: 20, kind: "movie" },
      { provider: MOVIES_ONLY, query: "a+b&c=d/e?f#g", lang: "en", limit: 1, kind: "series" },
      { provider: PROVIDER, query: "日本 😀", lang: "ja", limit: 8, kind: null },
    ]),
    ({ provider, query, lang, limit, kind }) => providerUrl(provider, query, { lang, limit, kind }),
  );
  parityCases(
    "extensions/personProviderUrl.cases.json",
    named<{ provider: SearchProvider; person: { name: string; tmdbId: string | null; role?: string | null }; lang: string; limit: number }>([
      { provider: PROVIDER, person: { name: "Hans Zimmer", tmdbId: "947" }, lang: "fr", limit: 30 },
      { provider: PROVIDER, person: { name: "Hans Zimmer", tmdbId: null, role: "Composer" }, lang: "fr", limit: 30 },
      { provider: PROVIDER, person: { name: "Agnès Varda", tmdbId: "6817", role: "Director" }, lang: "en", limit: 12 },
      { provider: PROVIDER, person: { name: "X", tmdbId: null, role: "Guest Star" }, lang: "fr", limit: 5 },
      { provider: PROVIDER, person: { name: "X", tmdbId: null, role: "" }, lang: "fr", limit: 5 },
      { provider: PROVIDER, person: { name: "X", tmdbId: null, role: "r".repeat(31) }, lang: "fr", limit: 5 },
      { provider: PROVIDER, person: { name: "X", tmdbId: null, role: null }, lang: "fr", limit: 5 },
    ]),
    ({ provider, person, lang, limit }) => personProviderUrl(provider as SearchProvider & { personPath: string }, person, { lang, limit }),
  );
  parityCases(
    "extensions/collectionProviderUrl.cases.json",
    named([
      { provider: PROVIDER, collectionId: 2344, lang: "fr", limit: 30 },
      { provider: { ...PROVIDER, pluginId: "à côté" }, collectionId: 10, lang: "en", limit: 4 },
    ]),
    ({ provider, collectionId, lang, limit }) =>
      collectionProviderUrl(provider as SearchProvider & { collectionPath: string }, collectionId, { lang, limit }),
  );
  parityCases(
    "extensions/readExternalResponse.cases.json",
    named<{ raw: unknown; provider: SearchProvider }>([
      { raw: { query: "matrix", correction: "  Matrix  ", complete: false, items: ITEMS, moreHref: "/guet/search?q=matrix" }, provider: PROVIDER },
      ...ITEMS.map((entry) => ({ raw: { items: [entry] }, provider: MOVIES_ONLY })),
      { raw: { items: [], complete: true, query: 4, moreHref: "//ailleurs.test" }, provider: PROVIDER },
      { raw: { items: [], complete: "false", correction: "c".repeat(150) }, provider: PROVIDER },
      { raw: { items: Array.from({ length: 30 }, (_, n) => ({ id: `m${n}`, title: `Film ${n}`, href: `/guet/m${n}` })) }, provider: PROVIDER },
      { raw: { items: "liste" }, provider: PROVIDER }, { raw: {}, provider: PROVIDER }, { raw: null, provider: PROVIDER },
      { raw: [], provider: PROVIDER }, { raw: "x", provider: PROVIDER },
    ]),
    ({ raw, provider }) => readExternalResponse(raw, provider),
  );
  parityCases(
    "extensions/withoutLibraryTwins.cases.json",
    named<{ items: ExternalSearchItem[]; library: Array<{ name: string; year?: number | null }> }>([
      { items: [item("a", "L'Œil du tigre", 1982), item("b", "Dune", 2021)], library: [] },
      { items: [item("a", "L'Œil du tigre", 1982), item("b", "Dune", 2021)], library: [{ name: "l oeil du TIGRE", year: 1982 }] },
      { items: [item("a", "Dune", 1984), item("b", "Dune", 2021)], library: [{ name: "Dune", year: 2021 }] },
      { items: [item("a", "Dune", null), item("b", "Dune", 2021)], library: [{ name: "DUNE" }, { name: "Dune", year: null }] },
      { items: [item("a", "Straße… Æon", 2001), item("b", "Łódź & Søren", 1999)], library: [{ name: "strasse aeon", year: 2001 }, { name: "Lodz Soren", year: 1999 }] },
      { items: [item("a", "WALL·E", 2008), item("b", "Amélie™", 2001.5)], library: [{ name: "Amelie", year: 2001.5 }, { name: "wall e", year: 2008 }] },
    ]),
    ({ items, library }) => withoutLibraryTwins(items, library),
  );
});
