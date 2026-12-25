/**
 * Parité de l'HISTORIQUE de la recherche et des FAVORIS de la bibliothèque
 * d'Octave avec le cœur Rust (`core/crates/tentacle-core/src/octave/search_history.rs`,
 * `lists/shelves.rs`) — cas communs `core/parity/octave/library.cases.json`.
 * Chaque cas est l'intention envoyée à la porte (`octave.searchHistory`, `octave.shelves`) ;
 * l'historique de l'appareil qu'un cas porte (`searches`, `tracks`) n'entre plus par
 * l'intention : le test Rust le pose dans le stockage de son hôte, où le cœur le lit et l'écrit.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { addPlace } from "../octave/lists/addPlace";
import { arrangeShelf, canMoveToTop, shelfOrderAfterMove } from "../octave/lists/libraryShelves";
import { seededRandom, trackOf } from "../octave/octaveParityKit.parity.test";
import type { OctaveDeviceStore } from "../octave/pages/deviceStore";
import { pushRecentMusicSearchTo, removeRecentMusicSearchFrom } from "../octave/pages/recentMusicSearches";
import { readDeviceSearchHistory, recentQueriesOf, recentTracksOf } from "../octave/pages/searchHistoryDevice";
import { parseShelfOrder, parseShelfSection, shelfKeyOf, shelfListKey, shelfPlaylistKey, type MusicShelfPlaylist } from "./musicLibraryShelves";
import { isSharedPlaylist } from "./musicPlaylistMembers";
import {
  EMPTY_SEARCH_HISTORY, forgetInSearchHistory, mergeSearchHistory, normalizeSearchQuery, parseSearchHistoryAdd, parseSearchHistoryForget, searchQueryKey,
  type MusicSearchHistory,
} from "./musicSearchHistory";

type Intent = { type: string; op: string } & Record<string, unknown>;
type Case = ParityInput<Intent>;

const NOW = 1_800_000_000_000;
const q = (text: string, at: number) => ({ text, at });
const t = (spec: string, at: number) => ({ track: trackOf(spec), at });
const CURRENT: MusicSearchHistory = { queries: [q("Daft Punk", NOW - 10), q("air", NOW - 20), q("Björk", NOW - 30)], tracks: [t("jf:a", NOW - 5), t("ext:b", NOW - 15)] };

const NORMALIZE: Case[] = ["  Daft   Punk \n", "a", "ab", "é", "𝄞", "x".repeat(200), "x".repeat(201), " \t ", "", "İstanbul  ÉTÉ", "﻿daft punk", 12, null, ["a"]].map((value) => ({
  name: `requête « ${typeof value === "string" ? value.slice(0, 24).replace(/\s/g, "␠") : JSON.stringify(value)} »`, input: { type: "searchHistory", op: "normalize", value },
}));

const many = (n: number) => Array.from({ length: n }, (_, i) => q(`recherche ${i}`, NOW - i));
const ADDS: Case[] = ([
  ["une recherche déjà connue repasse en tête, sa forme tapée gardée", { queries: [q("  daft   PUNK ", NOW)] }],
  ["un titre déjà connu repasse en tête", { tracks: [t("ext:b", NOW)] }],
  ["dates : dans le futur, nulle, négative, en texte, à virgule", { queries: [q("futur", NOW + 9_999), q("zero", 0), q("moins", -5), { text: "texte", at: "hier" }, q("virgule", NOW - 0.5)] }],
  ["entrées illisibles ignorées", { queries: [null, "texte", { text: 4 }, { text: "x" }, q("ok ok", NOW - 1)], tracks: [null, { track: null }, { track: { key: "", title: "t", artists: [] } }, { track: { key: "jf:z", title: "t" } }, { track: ["x"] }, t("jf:new", NOW - 2)] }],
  ["clé de titre de 300 puis 301 caractères", { tracks: [{ track: { key: "k".repeat(300), title: "t", artists: [] }, at: NOW - 1 }, { track: { key: "k".repeat(301), title: "t", artists: [] }, at: NOW - 1 }] }],
  ["instantané juste sous la limite, puis juste au-dessus", { tracks: [{ track: { key: "jf:fit", title: "é".repeat(8_192 - 39), artists: [] }, at: NOW }, { track: { key: "jf:big", title: "é".repeat(8_192 - 38), artists: [] }, at: NOW }] }],
  ["instantané avec des nombres et des caractères échappés", { tracks: [{ track: { key: "jf:n", title: 'a"b\\c\n\u0001', artists: [], n: [1, -2, 0.5, 1e21, 1.5e-7, 123456789012], deep: { ok: true, none: null } }, at: NOW }] }],
  ["vingt recherches : la limite tient", { queries: many(20) }],
  ["vingt et une recherches : refusé", { queries: many(21) }],
  ["corps vide", {}],
  ["recherches nulles : refusé", { queries: null }],
  ["titres qui ne sont pas une liste : refusé", { tracks: "x" }],
  ["corps qui est une liste : refusé", [q("ab", NOW)]],
  ["pas de corps : refusé", null],
] as [string, unknown][]).map(([name, body], i) => ({ name: `ajout — ${name}`, input: { type: "searchHistory", op: "add", current: i % 4 === 3 ? EMPTY_SEARCH_HISTORY : CURRENT, body, now: NOW, ...(i === 0 ? { max: 2 } : {}) } }));

const FORGETS: Case[] = ([
  ["une recherche, sans casse", { kind: "query", text: " DAFT  punk" }], ["une recherche inconnue", { kind: "query", text: "rien" }], ["une recherche vide : refusé", { kind: "query", text: "  " }],
  ["un titre", { kind: "track", key: "ext:demo:b" }], ["un titre sans clé : refusé", { kind: "track", key: "" }], ["tout", { kind: "all", text: "ignoré" }], ["sorte inconnue : refusé", { kind: "some" }],
  ["une liste : refusé", [{ kind: "all" }]], ["rien : refusé", null], ["un texte : refusé", "all"],
] as [string, unknown][]).map(([name, body]) => ({ name: `effacer — ${name}`, input: { type: "searchHistory", op: "forget", current: CURRENT, body } }));

const SEARCHES = JSON.stringify(["Daft Punk", "air", 4, "Björk", "a", "b", "c", "d", "e", "f"]);
const TRACKS = JSON.stringify([t("jf:a", NOW - 50), { track: trackOf("jf:bad"), at: "hier" }, { at: NOW }, t("ext:b", NOW - 10), t("jf:a", NOW - 1), ...Array.from({ length: 8 }, (_, i) => t(`jf:m${i}`, NOW - 100 - i))]);
const DEVICES: Case[] = ([
  ["appareil neuf", {}], ["recherches et titres gardés", { searches: SEARCHES, tracks: TRACKS }], ["stockage illisible", { searches: "{oups", tracks: "null" }],
  ["stockage qui n'est pas une liste", { searches: '{"0":"a"}', tracks: '"x"' }], ["stockage vide", { searches: "", tracks: "" }],
  ["une recherche validée passe en tête", { searches: SEARCHES, push: "  AIR " }], ["une recherche neuve chasse la plus ancienne", { searches: SEARCHES, push: "nouvelle   recherche" }],
  ["une recherche trop courte ne change rien", { searches: SEARCHES, push: " x " }], ["oublier une recherche", { searches: SEARCHES, remove: " björk " }],
  ["oublier une recherche inconnue", { searches: SEARCHES, tracks: TRACKS, remove: "rien" }], ["valider sur un appareil neuf", { push: "première" }],
] as [string, Record<string, unknown>][]).map(([name, fields]) => ({ name: `appareil — ${name}`, input: { type: "searchHistory", op: "device", now: NOW, ...fields } }));

function arranges(): Case[] {
  const out: Case[] = [];
  for (let seed = 1; seed <= 70; seed += 1) {
    const rand = seededRandom(seed * 7_907);
    const size = [0, 1, 3, 6, 12, 30][seed % 6] as number;
    const flag = () => [true, false, undefined][Math.floor(rand() * 3)];
    const item = (key: string) => { const favorite = flag(); return favorite === undefined ? { key } : { key, favorite }; };
    const listing = Array.from({ length: size }, (_, i) => item(rand() < 0.07 && i > 0 ? `k${i - 1}` : `k${i}`));
    const favorites = [...listing.filter(() => rand() < 0.3).map((i) => item(i.key)), ...(rand() < 0.5 ? [item("away1"), item("away2")] : []), ...(rand() < 0.2 ? [item("away1")] : [])];
    const pool = [...listing.map((i) => i.key), "away1", "away2", "gone"];
    const order = pool.filter(() => rand() < 0.6).sort(() => rand() - 0.5);
    out.push({ name: `rubrique tirée n° ${seed} — ${size} éléments, ${favorites.length} favoris`, input: { type: "shelves", op: "arrange", favorites, listing, order: seed % 7 === 0 ? [] : order, orderRest: seed % 2 === 0 } });
  }
  return out;
}

const SECTION = ["a", "b", "c", "d"];
const MOVES: Case[] = ([
  ["glisser vers le bas", "a", 2, []], ["glisser en tête", "d", 0, []], ["au-delà de la fin", "b", 99, []], ["place négative", "c", -3, []], ["clé absente de la section", "z", 1, ["x"]],
  ["les autres sections gardent leur rang", "c", 0, ["y", "x", "a"]], ["à sa place", "b", 1, ["x"]],
] as [string, string, number, string[]][]).map(([name, key, to, keep]) => ({ name: `ordre — ${name}`, input: { type: "shelves", op: "move", order: ["x", "d", "gone", "y", "a"], section: SECTION, key, to, keep } }));

const ID = "3F2504E0-4F89-11D3-9A0C-0305E82C3301";
const libraryPlaylist = { kind: "library", playlist: { jellyfinId: ID, name: "P", trackCount: 1, durationMs: null, artworkUrl: null, editable: true } };
const externalPlaylist = { kind: "external", playlist: { key: "ext:sillon:pl1", external: { pluginId: "sillon", id: "pl1" }, title: "P", owner: null, trackCount: null, artworkUrl: null } };
const PARSES: Case[] = ([
  ["rubrique connue", { section: "albums" }], ["rubrique inconnue", { section: "tracks" }], ["rubrique qui n'est pas un texte", { section: 2 }],
  ["ordre avec un doublon", { section: "playlists", order: { keys: ["a", "b", "a", "c"] } }], ["ordre à clé vide", { order: { keys: ["a", ""] } }], ["ordre à clé trop longue", { order: { keys: ["é".repeat(301)] } }],
  ["ordre à clé de 300", { order: { keys: ["𝄞".repeat(150)] } }], ["ordre qui n'est pas une liste", { order: { keys: "a,b" } }], ["ordre sans clés", { order: {} }], ["ordre nul", { order: null }],
  ["ordre qui est une liste", { order: ["a"] }], ["ordre avec un nombre", { order: { keys: ["a", 3] } }],
  ["élément de la bibliothèque", { item: { jellyfinId: ID, key: "jf:x" } }], ["élément d'extension", { item: { jellyfinId: null, external: { pluginId: "sillon", id: "al:1" }, key: "k" } }],
  ["élément sans rien", { item: { jellyfinId: null } }], ["élément à clé seule", { item: { jellyfinId: null, external: null, key: "ext:x:1" } }], ["identifiant vide : la suite", { item: { jellyfinId: "", key: "repli" } }],
  ["playlist de la bibliothèque", { playlist: libraryPlaylist }], ["playlist d'extension", { playlist: externalPlaylist }],
] as [string, Record<string, unknown>][]).map(([name, fields]) => ({ name: `lecture — ${name}`, input: { type: "shelves", op: "parse", ...fields } }));

const owner = { userId: "u1", name: "A" };
const PLACES: Case[] = ([
  ["à soi, serveur qui date l'ajout : en tête", { onTop: true, end: 12 }], ["à soi, serveur d'avant : la fin", { onTop: false, end: 12 }], ["sans place de fin connue", { onTop: false }],
  ["partagée, propriétaire avec un membre : en tête (12/12)", { sharing: { role: "owner", owner, members: [{ userId: "u2", name: "B" }] }, onTop: true, end: 7 }],
  ["partagée, on en est membre : en tête (12/12)", { sharing: { role: "member", owner, members: [] }, onTop: true }],
  ["partage sans membre : en tête", { sharing: { role: "owner", owner, members: [] }, onTop: true, end: 3 }], ["partage nul", { sharing: null, onTop: true, end: 3 }],
] as [string, Record<string, unknown>][]).map(([name, fields]) => ({ name: `place d'un ajout — ${name}`, input: { type: "shelves", op: "addPlace", ...fields } }));

const INPUTS = [...NORMALIZE, ...ADDS, ...FORGETS, ...DEVICES, ...arranges(), ...MOVES, ...PARSES, ...PLACES];

const storeOf = (intent: Intent): OctaveDeviceStore => {
  const values = new Map<string, string>();
  if (typeof intent.searches === "string") values.set("tentacle_octave_recent_searches", intent.searches);
  if (typeof intent.tracks === "string") values.set("tentacle_octave_recent_search_tracks", intent.tracks);
  return { getItem: (key) => values.get(key) ?? null, setItem: (key, value) => void values.set(key, value), removeItem: (key) => void values.delete(key) };
};

const HISTORY = { history: null, text: null, key: null, forgot: null, recentQueries: [], recentTracks: [], deviceSearches: null };
const SHELVES = { arrangement: null, order: null, canMoveToTop: false, section: null, listKey: null, key: null, playlistKey: null, place: null, shared: false };

function answer(intent: Intent): unknown {
  const i = intent as unknown as Record<string, never>;
  if (intent.type === "searchHistory") {
    if (intent.op === "normalize") return { ...HISTORY, text: normalizeSearchQuery(intent.value), key: typeof intent.value === "string" ? searchQueryKey(intent.value) : null };
    if (intent.op === "add") {
      const add = parseSearchHistoryAdd(intent.body, i.now);
      return { ...HISTORY, history: add ? mergeSearchHistory(i.current, add, ...(typeof intent.max === "number" ? [intent.max] : [])) : null };
    }
    if (intent.op === "forget") {
      const forgot = parseSearchHistoryForget(intent.body);
      return { ...HISTORY, forgot, history: forgot ? forgetInSearchHistory(i.current, forgot) : null };
    }
    const history = readDeviceSearchHistory(storeOf(intent), i.now);
    const deviceSearches = typeof intent.push === "string" ? pushRecentMusicSearchTo(storeOf(intent), intent.push) : typeof intent.remove === "string" ? removeRecentMusicSearchFrom(storeOf(intent), intent.remove) : null;
    return { ...HISTORY, history, recentQueries: recentQueriesOf(history), recentTracks: recentTracksOf(history), deviceSearches };
  }
  if (intent.op === "arrange") {
    type Item = { key: string; favorite?: boolean };
    const [favorites, listing] = [intent.favorites as Item[], intent.listing as Item[]];
    const out = arrangeShelf<Item>({ favorites, listing, keyOf: (item) => item.key, favoriteOf: (item) => item.favorite, order: i.order, orderRest: i.orderRest });
    const ref = (item: Item) => (listing.includes(item) ? { from: "listing", index: listing.indexOf(item) } : { from: "favorites", index: favorites.indexOf(item) });
    return { ...SHELVES, arrangement: { favorites: out.favorites.map(ref), rest: out.rest.map((item) => listing.indexOf(item)) } };
  }
  if (intent.op === "move") return { ...SHELVES, order: shelfOrderAfterMove(i.order, i.section, i.key, i.to, i.keep), canMoveToTop: canMoveToTop(i.section, i.key) };
  if (intent.op === "parse") {
    const section = parseShelfSection(intent.section);
    return {
      ...SHELVES, section, listKey: section ? shelfListKey(section) : null, order: "order" in intent ? parseShelfOrder(intent.order) : null,
      key: "item" in intent ? shelfKeyOf(i.item) : null, playlistKey: "playlist" in intent ? shelfPlaylistKey(intent.playlist as MusicShelfPlaylist) : null,
    };
  }
  const playlist = { sharing: intent.sharing } as Parameters<typeof isSharedPlaylist>[0];
  return { ...SHELVES, place: addPlace(playlist, i.onTop, intent.end as number | undefined) ?? null, shared: isSharedPlaylist(playlist) };
}

describe("historique de recherche et favoris de la bibliothèque — parité", () => {
  parityCases("octave/library.cases.json", INPUTS, answer);
});
