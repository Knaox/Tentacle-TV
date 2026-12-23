/**
 * Parité des titres ATTENDUS (routes `access` et `mine` du contrat `titles`)
 * avec le cœur Rust (`core/crates/tentacle-core/src/extensions/titles_mine.rs`)
 * — cas communs `core/parity/extensions/*.cases.json`, posés par la porte.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  myTitlesUrl, readMyTitles, readTitlesAccess, seasonRuns, titlesAccessUrl, withMyTitle, type MyTitle,
} from "./pluginTitlesMine";
import type { TitleOrigin } from "./pluginTitleOrigin";
import type { TitleProvider } from "./pluginTitles";

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

const FULL_PROVIDER: TitleProvider = {
  pluginId: "guet", statePath: "/titles/state", requestPath: "/titles/request", accessPath: "/titles/access",
  minePath: "/titles/mine", seasonsPath: "/titles/seasons", gapsPath: "/titles/gaps",
};
const BARE_PROVIDER: TitleProvider = {
  pluginId: "atlas des titres", statePath: "/state", requestPath: null, accessPath: null, minePath: null,
  seasonsPath: null, gapsPath: null,
};

const base = { key: "movie:603", title: "Matrix", state: "pending" };
const MINE: unknown[] = [
  base,
  { ...base, year: 1999, imageUrl: "https://image.test/matrix.jpg" },
  { ...base, year: "1999", imageUrl: "HTTP://image.test/matrix.jpg" },
  { ...base, year: "99" }, { ...base, year: 1869 }, { ...base, year: 2201 }, { ...base, year: 1999.5 }, { ...base, year: " 1999" },
  { ...base, imageUrl: "ftp://image.test/x" }, { ...base, imageUrl: `https://image.test/${"a".repeat(500)}` },
  { ...base, imageUrl: `https://image.test/${"a".repeat(481)}` }, { ...base, imageUrl: `https://image.test/${"a".repeat(482)}` },
  { ...base, year: "02000" }, { ...base, year: "1999.0" },
  { ...base, state: "arriving", percent: 42.5, etaSeconds: 90.5 },
  { ...base, state: "arriving", percent: -4, etaSeconds: 0 },
  { ...base, state: "arriving", percent: 140, etaSeconds: 604800 },
  { ...base, state: "arriving", percent: "42", etaSeconds: 604801 },
  { ...base, state: "arriving", etaSeconds: 0.4 },
  { ...base, state: "importing", percent: 99, etaSeconds: 12 },
  { ...base, state: "blocked", percent: 10 },
  { ...base, state: "gone" }, { ...base, state: null }, { key: "movie:603", title: "Matrix" },
  { ...base, title: "   " }, { ...base, title: 12 }, { ...base, title: `  ${"t".repeat(220)}  ` },
  { ...base, key: "film:603" }, { ...base, key: 603 }, { title: "Sans clé", state: "pending" },
  { key: "tv:1399", title: "Série", state: "pending", seasons: [3, 1, 2, 2, 1.5, -1, 1000, "4", 0] },
  { key: "tv:1399", title: "Série", state: "pending", seasons: [] },
  { key: "tv:1399", title: "Série", state: "pending", seasons: "1,2" },
  { key: "tv:1399", title: "Série", state: "arriving", seasons: Array.from({ length: 130 }, (_, n) => 129 - n), percent: 3 },
  { ...base, seasons: [1, 2] },
  null, "titre", [],
];

const title = (key: string, name: string): MyTitle => ({
  key: key as MyTitle["key"], mediaType: key.startsWith("tv") ? "tv" : "movie", tmdbId: Number(key.split(":")[1]),
  title: name, year: null, imageUrl: null, seasons: null, state: "pending", percent: null, etaSeconds: null,
});

describe("titres attendus des extensions — parité", () => {
  parityCases(
    "extensions/titlesAccessUrl.cases.json",
    named([{ provider: FULL_PROVIDER }, { provider: BARE_PROVIDER }]),
    ({ provider }) => titlesAccessUrl(provider),
  );
  parityCases(
    "extensions/myTitlesUrl.cases.json",
    named<{ provider: typeof FULL_PROVIDER; lang: string; origin?: TitleOrigin | null }>([
      { provider: FULL_PROVIDER, lang: "fr" }, { provider: FULL_PROVIDER, lang: "en", origin: "tv" },
      { provider: FULL_PROVIDER, lang: "fr", origin: null }, { provider: BARE_PROVIDER, lang: "fr", origin: "tv" },
      { provider: FULL_PROVIDER, lang: "fr", origin: "" as TitleOrigin },
    ]),
    ({ provider, lang, origin }) => myTitlesUrl(provider, lang, origin),
  );
  parityCases(
    "extensions/readTitlesAccess.cases.json",
    named([{ request: true }, { request: false }, { request: "true" }, {}, null, [true], "oui", { request: 1 }].map((raw) => ({ raw }))),
    ({ raw }) => readTitlesAccess(raw),
  );
  parityCases(
    "extensions/readMyTitles.cases.json",
    named<{ raw: unknown }>([
      ...MINE.map((item) => ({ raw: { items: [item] } })),
      { raw: { items: MINE } },
      { raw: { items: Array.from({ length: 70 }, (_, n) => ({ key: `movie:${n + 1}`, title: `Film ${n + 1}`, state: "pending" })) } },
      { raw: { items: "liste" } }, { raw: null }, { raw: [] }, { raw: {} },
    ]),
    ({ raw }) => readMyTitles(raw),
  );
  parityCases(
    "extensions/withMyTitle.cases.json",
    named([
      { list: [] as MyTitle[], title: title("movie:603", "Matrix") },
      { list: [title("tv:1399", "Série"), title("movie:603", "Ancien")], title: title("movie:603", "Matrix") },
      { list: Array.from({ length: 50 }, (_, n) => title(`movie:${n + 1}`, `Film ${n + 1}`)), title: title("tv:7", "Nouvelle") },
    ]),
    ({ list, title: added }) => withMyTitle(list, added),
  );
  parityCases(
    "extensions/seasonRuns.cases.json",
    named([[1, 2, 3, 4, 6], [2, 1], [3, 3, 5, 4, 9, 0], [], [7], [1, 2], [1, 2, 3], [10, 11, 12, 20, 21, 30]].map((seasons) => ({ seasons }))),
    ({ seasons }) => seasonRuns(seasons),
  );
});
