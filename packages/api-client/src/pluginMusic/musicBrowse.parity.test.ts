/**
 * Parité de ce qu'une extension de musique donne à PARCOURIR avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/extension/browse.rs`, `moods.rs`) — cas communs
 * `core/parity/octave/extension-browse.cases.json` : une page de recherche lue, des pages fusionnées (la
 * bibliothèque gagne), les suggestions crues une à une, les ambiances validées, la teinte assombrie de leur carte.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { readMusicMood, readMusicMoods, type ExternalMusicSearchPage } from "@tentacle-tv/shared/music";
import { shade } from "@tentacle-tv/shared/octave";
import { mergeExternalMusicPages, readMusicSearchPage } from "./musicSearchMerge";
import { readMusicSuggestions } from "./useMusicSuggest";

type Ask =
  | { rule: "page"; raw: unknown; query: string }
  | { rule: "merge"; pages: unknown[]; recordings: string[]; releases: string[] }
  | { rule: "suggestions"; raw: unknown }
  | { rule: "mood"; raw: unknown }
  | { rule: "moods"; raw: unknown }
  | { rule: "shade"; color: string; amount: number };

const A = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const B = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";
const track = (key: string, recording: string | null = null) => ({ key, title: key, mbids: { recording } });
const album = (key: string, release: string | null = null) => ({ key, title: key, mbids: { release } });
const page = (over: Record<string, unknown> = {}) => ({ complete: false, cursor: "c", tracks: [], albums: [], artists: [], ...over });
const mood = (over: Record<string, unknown> = {}) => ({ id: "chill", name: "Détente", color: "#3B7A8C", ...over });

const ask = (name: string, input: Ask): ParityInput<Ask> => ({ name, input });
const read = (name: string, raw: unknown, query = "aube") => ask(`page — ${name}`, { rule: "page", raw, query });
const merge = (name: string, pages: unknown[], recordings: string[] = [], releases: string[] = []) =>
  ask(`fusion — ${name}`, { rule: "merge", pages, recordings, releases });

const CASES: ParityInput<Ask>[] = [
  read("rien", null),
  read("un texte", "page"),
  read("une liste", []),
  read("sans artistes", { tracks: [], albums: [] }),
  read("vide", page()),
  read("finie, sans curseur", page({ complete: true, cursor: null })),
  read("complete n'est cru que vrai", page({ complete: "oui", cursor: "" })),
  read("curseur non texte", page({ cursor: 4 })),
  read("éléments sans clé écartés", page({ tracks: [track("t1"), { title: "x" }, null, "t"], albums: [album("a1"), {}], artists: [{ key: "ar1" }, { key: 4 }] })),
  read("replace et provisional vrais", page({ replace: true, provisional: true })),
  read("replace et provisional faux", page({ replace: false, provisional: "oui" })),
  read("meilleur résultat : un titre", page({ top: { kind: "track", track: track("t1") } })),
  read("meilleur résultat : un album et ses titres", page({ top: { kind: "album", album: album("a1"), tracks: [track("t1"), 4, track("t2"), track("t3"), track("t4")] } })),
  read("meilleur résultat : un artiste sans titres", page({ top: { kind: "artist", artist: { key: "ar1" } } })),
  read("meilleur résultat : une playlist", page({ top: { kind: "playlist", playlist: { key: "p1" }, tracks: [track("t1")] } })),
  read("meilleur résultat : aucun (null)", page({ top: null })),
  read("meilleur résultat : sans forme", page({ top: { kind: "album", album: { title: "sans clé" } } })),
  read("meilleur résultat : type inconnu", page({ top: { kind: "radio", radio: { key: "r" } } })),
  read("playlists", page({ playlists: [{ key: "p1" }, { name: "sans clé" }, null] })),
  read("playlists non liste", page({ playlists: "p" })),
  merge("aucune page", []),
  merge("une page", [page({ tracks: [track("t1"), track("t2")], albums: [album("a1")], artists: [{ key: "ar1" }] })]),
  merge("chaque clé une fois", [page({ tracks: [track("t1"), track("t2")] }), page({ tracks: [track("t2"), track("t3")], complete: true, cursor: null })]),
  merge("la bibliothèque gagne", [page({ tracks: [track("t1", A), track("t2", B), track("t3")], albums: [album("a1", B), album("a2", A)] })], [A], [B]),
  merge("un MBID en majuscules est le même", [page({ tracks: [track("t1", A.toUpperCase()), track("t2", ` ${B} `)] })], [A, B]),
  merge("un MBID mal formé n'est dans aucune bibliothèque", [page({ tracks: [track("t1", "pas-un-mbid")] })], ["pas-un-mbid"]),
  merge("une page qui remplace sert de base", [page({ tracks: [track("t1")], artists: [{ key: "ar1" }] }), page({ replace: true, tracks: [track("t2")] }), page({ tracks: [track("t3")], artists: [{ key: "ar2" }] })]),
  merge("la dernière qui remplace", [page({ replace: true, tracks: [track("t1")] }), page({ replace: true, tracks: [track("t2")] })]),
  merge("le meilleur résultat de la dernière page qui en dit un", [page({ top: { kind: "track", track: track("t1") } }), page({ tracks: [track("t2")] })]),
  merge("un meilleur résultat retiré (null)", [page({ top: { kind: "track", track: track("t1") } }), page({ top: null })]),
  merge("le meilleur résultat d'avant la page qui remplace est oublié", [page({ top: { kind: "track", track: track("t1") } }), page({ replace: true })]),
  merge("playlists, une fois", [page({ playlists: [{ key: "p1" }] }), page({ playlists: [{ key: "p1" }, { key: "p2" }] })]),
  merge("finie : la dernière le dit", [page(), page({ complete: true })]),
  merge("finie : plus de curseur", [page({ cursor: null })]),
  merge("pas finie", [page({ complete: true, cursor: null }), page()]),
  merge("provisoire", [page({ provisional: true })]),
  merge("plus provisoire", [page({ provisional: true }), page()]),
  ask("suggestions — rien", { rule: "suggestions", raw: null }),
  ask("suggestions — pas une liste", { rule: "suggestions", raw: { suggestions: "non" } }),
  ask("suggestions — crues une à une", { rule: "suggestions", raw: { suggestions: [
    { kind: "track", title: "Aube", text: "aube", subtitle: 4, playable: "no", playableReason: "region" },
    { kind: "track", title: "Brume", text: "brume", playable: "yes", playableReason: 4 },
    { kind: "artist", title: "Artiste", text: "artiste", subtitle: "x", playable: "no" },
    { kind: "album", title: "Album", text: "album", subtitle: null },
    { kind: "radio", title: "x", text: "x" }, { kind: "album", title: "sans texte" }, { kind: "album", text: "sans titre" }, null, "rien",
  ] } }),
  ask("suggestions — coupées à 200 caractères", { rule: "suggestions", raw: { suggestions: [{ kind: "album", title: "é".repeat(300), text: "😀".repeat(150), subtitle: "s".repeat(250) }] } }),
  ask("suggestions — vingt au plus", { rule: "suggestions", raw: { suggestions: Array.from({ length: 30 }, (_, i) => ({ kind: "album", title: `A${i}`, text: "a" })) } }),
  ask("ambiance — bien formée", { rule: "mood", raw: mood({ artworkUrl: "https://x.test/a.jpg", keywords: ["Chill", "relax", "chill", "", 7, "DÉTENTE"] }) }),
  ask("ambiance — nom entouré d'espaces", { rule: "mood", raw: mood({ name: " Détente " }) }),
  ask("ambiance — image non texte", { rule: "mood", raw: mood({ artworkUrl: 4 }) }),
  ask("ambiance — image trop longue", { rule: "mood", raw: mood({ artworkUrl: "h".repeat(2_001) }) }),
  ask("ambiance — mots trop longs ou trop nombreux", { rule: "mood", raw: mood({ keywords: ["m".repeat(41), ...Array.from({ length: 40 }, (_, i) => `mot${i}`)] }) }),
  ask("ambiance — clé en majuscules", { rule: "mood", raw: mood({ id: "Chill" }) }),
  ask("ambiance — clé trop longue", { rule: "mood", raw: mood({ id: "a".repeat(41) }) }),
  ask("ambiance — nom vide", { rule: "mood", raw: mood({ name: "   " }) }),
  ask("ambiance — nom trop long", { rule: "mood", raw: mood({ name: "n".repeat(61) }) }),
  ask("ambiance — couleur sans dièse", { rule: "mood", raw: mood({ color: "3B7A8C" }) }),
  ask("ambiance — couleur courte", { rule: "mood", raw: mood({ color: "#3B7" }) }),
  ask("ambiance — rien", { rule: "mood", raw: null }),
  ask("ambiances — rien", { rule: "moods", raw: null }),
  ask("ambiances — pas une liste", { rule: "moods", raw: { moods: "non" } }),
  ask("ambiances — une clé une fois, les mal formées écartées", { rule: "moods", raw: { moods: [mood(), mood({ name: "Doublon" }), mood({ id: "X" }), mood({ id: "sport", name: "Sport" })] } }),
  ask("ambiances — quarante au plus", { rule: "moods", raw: { moods: Array.from({ length: 45 }, (_, i) => mood({ id: `m${i}` })) } }),
  ...["#3B7A8C", "#ffffff", "#000000", "#7B2D5E", "#A0522D", "#2f4f8f", "#c08a2a", "bleu", "#12345"].flatMap((color) =>
    [0, 0.25, 0.4, 0.5, 1].map((amount) => ask(`teinte assombrie — ${color} à ${amount}`, { rule: "shade", color, amount }))),
];

function answer(input: Ask): unknown {
  if (input.rule === "page") return readMusicSearchPage(input.raw, input.query);
  if (input.rule === "merge") {
    const pages = input.pages.map((raw) => readMusicSearchPage(raw, "aube")).filter((p): p is ExternalMusicSearchPage => p !== null);
    return mergeExternalMusicPages(pages, new Set(input.recordings), new Set(input.releases));
  }
  if (input.rule === "suggestions") return readMusicSuggestions(input.raw);
  if (input.rule === "mood") return readMusicMood(input.raw);
  if (input.rule === "shade") return shade(input.color, input.amount);
  return readMusicMoods(input.raw);
}

describe("ce qu'une extension de musique donne à parcourir — parité", () => {
  parityCases("octave/extension-browse.cases.json", CASES, answer);
});
