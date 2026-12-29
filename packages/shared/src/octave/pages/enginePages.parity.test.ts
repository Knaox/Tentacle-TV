/**
 * Parité des PAGES et de la RECHERCHE d'Octave avec le cœur Rust (`core/crates/tentacle-core/src/octave/{entity,search}`) — cas
 * communs `core/parity/octave/{listened-cards,named-moods,album-notes,shared-track,disc-order}.cases.json`, rejoués par la règle
 * portée (`octave/search/parity_tests.rs`, `octave/entity/tests.rs`).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { albumNotesOf, findShazamLink, localSharedTrackQuery, type ExternalMusicMood, type MusicTrack } from "../../music";
import { seededRandom } from "../octaveParityKit.parity.test";
import { inDiscOrder } from "./albumModel";
import { moodsNamedBy } from "./moodModel";
import { buildListenedCards, type SearchHomeSources } from "./searchHomeModel";
import type { SearchListen } from "./searchListens";

const TITLES = ["Believer", "Imagine", "Thunder", "Évidemment", "Feel Good Inc.", "Nuit d'été", "Air"];
const ARTISTS = ["Imagine Dragons", "John Lennon", "Air", "Orelsan", "Gorillaz", "Ólafur Arnalds"];
const ALBUMS = ["Evolve", "Imagine", "Moon Safari", "Civilisation", null];
const QUERIES = ["imagine dragons", "Imagine", "air", "EVIDEMMENT", "nuit d ete", "moon", "gorillaz feel", "rien de tel", " ", "olafur"];

function track(rand: () => number, key: string): MusicTrack {
  const of = <T>(list: readonly T[]) => list[Math.floor(rand() * list.length)]!;
  const album = of(ALBUMS);
  return {
    key, title: of(TITLES), artists: rand() < 0.1 ? [] : [{ name: of(ARTISTS), mbid: null, jellyfinId: null }],
    album: album ? { title: album, jellyfinId: rand() < 0.4 ? `al-${album.length}` : null, mbid: null } : null, artworkUrl: rand() < 0.5 ? `/c/${key}` : null,
  } as unknown as MusicTrack;
}

const listened: ParityInput<SearchHomeSources>[] = Array.from({ length: 60 }, (_, at) => {
  const rand = seededRandom(7_000 + at);
  const some = <T>(max: number, make: (i: number) => T) => Array.from({ length: Math.floor(rand() * (max + 1)) }, (_x, i) => make(i));
  const key = () => `t${Math.floor(rand() * 12)}`;
  const recents = [...new Set(some(8, () => QUERIES[Math.floor(rand() * QUERIES.length)]!))];
  const listens: SearchListen[] = some(10, (i) => ({
    track: track(rand, key()), query: rand() < 0.5 ? QUERIES[Math.floor(rand() * QUERIES.length)]! : null, albumTarget: rand() < 0.4 ? `cible-${Math.floor(rand() * 4)}` : null, at: 1_000 - i,
  }));
  return { name: `écoutes ${at}`, input: { recents, listens, history: some(6, () => track(rand, key())) } };
});

const MOODS: ExternalMusicMood[] = [
  { id: "chill", name: "Détente", color: "#112233", artworkUrl: null, keywords: ["détente", "chill", "relax"] },
  { id: "sleep", name: "Sommeil", color: "#112233", artworkUrl: null, keywords: ["sommeil", "dormir", "sleep"] },
  { id: "sport", name: "Sport", color: "#112233", artworkUrl: null, keywords: ["sport", "running", "salle de sport"] },
  { id: "party", name: "Soirée", color: "#112233", artworkUrl: null, keywords: ["soirée", "fête", "party"] },
];
const NAMED = ["Chill", "musique pour dormir", "chill vibes", "détent", "running up that hill", "spo", "", "la", "SOIREE", "salle de sport", "playlist fête", "sport running", "pour le sport party", "rel", "relax!", "d'été", "  sleep  "];

const NOTES = [
  null, "", "  \n ", "Libre de droit.", "Source : https://exemple.org/a.\n\n  Licence CC-BY (http://x.y/z)  ", "https://a.b/c?d=e&f=(g)", "« https://a.b/c » fin", "Deux https://a.b, https://c.d ; fin",
  "http://", "voir https:// puis rien", "a\r\nb\r\n\r\nc", "https://é.fr/ñ!?", "<https://a.b>", "texte https://a.b/c). suite https://a.b/d",
];

const SHARED = [
  "https://www.shazam.com/track/20066955/blinding-lights", "https://www.shazam.com/song/6773775295/the-feeling", "https://shazam.com/fr-fr/song/123/ma-chanson?referrer=share", "https://www.shazam.com/track/42",
  "https://shz.am/t20066955", "https://evil.com/track/1/x", "https://www.shazam.com/artist/1/x", "https://user:pw@www.shazam.com/track/1/x", "pas un lien", "https://www.shazam.com/track/1/x/y",
  "I used Shazam to discover Blinding Lights by The Weeknd. https://www.shazam.com/track/20066955/blinding-lights.", "J'ai utilisé Shazam pour découvrir Alors on danse de Stromae. https://www.shazam.com/track/1/x",
  "J'ai découvert Désenchantée de Mylène Farmer avec Shazam https://shz.am/t1", "voir https://a.b puis https://shz.am/t2 !", "https://www.shazam.com/track/7/caf%C3%A9_cr%C3%A8me+noir", "HTTPS://WWW.SHAZAM.COM/track/9/Un-Titre",
];

const discs: ParityInput<Pick<MusicTrack, "key" | "discNumber" | "trackNumber">[]>[] = Array.from({ length: 40 }, (_, at) => {
  const rand = seededRandom(9_000 + at);
  const number = (max: number) => (rand() < 0.2 ? null : 1 + Math.floor(rand() * max));
  return { name: `disques ${at}`, input: Array.from({ length: Math.floor(rand() * 9) }, (_x, i) => ({ key: `t${i}`, discNumber: number(3), trackNumber: number(5) })) };
});

describe("parité des pages et de la recherche d'Octave", () => {
  parityCases("octave/listened-cards.cases.json", listened, (input) => buildListenedCards(input));
  parityCases("octave/named-moods.cases.json", NAMED.map((query) => ({ name: `« ${query} »`, input: { query, moods: MOODS } })), ({ query, moods }) => moodsNamedBy(query, moods).map((mood) => mood.id));
  parityCases("octave/album-notes.cases.json", NOTES.map((text, at) => ({ name: `notes ${at}`, input: text })), (text) => albumNotesOf({ description: text }).map((line) => line.map((part) => ({ text: part.text, url: part.kind === "link" ? part.url : null }))));
  parityCases("octave/shared-track.cases.json", SHARED.map((text) => ({ name: text, input: text })), (text) => {
    const link = findShazamLink(text);
    return { link: link !== null, query: link ? (localSharedTrackQuery(text, link)?.query ?? null) : null };
  });
  parityCases("octave/disc-order.cases.json", discs, (tracks) => {
    const { ordered, discs: found } = inDiscOrder(tracks as MusicTrack[]);
    return { keys: ordered.map((one) => one.key), discs: found };
  });
});
