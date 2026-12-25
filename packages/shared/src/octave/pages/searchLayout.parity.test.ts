/**
 * Parité de la MISE EN PAGE d'une recherche d'Octave avec le cœur Rust (`core/crates/tentacle-core/src/octave/pages/
 * search_layout.rs`) — cas communs `core/parity/octave/search-layout.cases.json` : bibliothèque et extension mêlées
 * (jumeaux par MBID, par titre et artiste, recueils, meilleur résultat de chaque sorte, doublons), rejoués par la
 * porte (`octave.page` › `searchLayout`). La sortie porte en plus `empty` (`isEmptyLayout`).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ExternalMusicPlaylist, ExternalMusicTop, MusicAlbum, MusicArtist, MusicSearchResponse, MusicTrack } from "../../music";
import { seededRandom } from "../octaveParityKit.parity.test";
import { isEmptyLayout, layoutSearch, type ShownExternalLists } from "./searchLayout";

type Input = { library: MusicSearchResponse | null; external: ShownExternalLists | null };

const MBID = (n: number) => `${String(n).padStart(8, "0")}-0000-4000-8000-000000000000`;
const NAMES = ["Thunder", "Believer", "Lemon", "Paranoid Android", "Feel Good Inc.", "Évidemment", "Sucker for Pain"];
const ARTISTS = ["Imagine Dragons", "Kenshi Yonezu", "Radiohead", "Gorillaz", "Various Artists", "Lil Wayne feat. Logic"];

function track(rand: () => number, key: string, library: boolean): MusicTrack {
  const title = NAMES[Math.floor(rand() * NAMES.length)]!;
  const name = ARTISTS[Math.floor(rand() * ARTISTS.length)]!;
  const pick = rand();
  return {
    key, jellyfinId: library ? key : null, external: library ? null : { pluginId: "x", id: key },
    title: pick < 0.15 ? title.toUpperCase() : pick < 0.25 ? `${title} (Remastered 2011)` : title,
    artists: [{ name, mbid: rand() < 0.2 ? MBID(Math.floor(rand() * 3)) : null, jellyfinId: null }],
    album: rand() < 0.5 ? { title: rand() < 0.5 ? "Evolve" : "Mixtape", mbid: null, jellyfinId: null } : null,
    durationMs: rand() < 0.2 ? null : 180_000 + Math.floor(rand() * 4) * 1_500, trackNumber: null, discNumber: null, year: null, artworkUrl: null,
    mbids: { recording: rand() < 0.25 ? MBID(10 + Math.floor(rand() * 4)) : null, release: null, releaseGroup: null, artists: [] },
    availability: library ? "library" : "remote", format: null, favorite: false,
  };
}

function album(rand: () => number, key: string, library: boolean): MusicAlbum {
  const kinds = ["album", "compilation", "soundtrack", "single"] as const;
  return {
    key, jellyfinId: library ? key : null, external: library ? null : { pluginId: "x", id: key },
    title: rand() < 0.5 ? "Evolve" : rand() < 0.5 ? "Origins (Deluxe Edition)" : "Origins",
    artists: rand() < 0.15 ? [] : [{ name: ARTISTS[Math.floor(rand() * ARTISTS.length)]!, mbid: rand() < 0.2 ? MBID(1) : null, jellyfinId: null }],
    year: null, releaseDate: null, kind: kinds[Math.floor(rand() * kinds.length)]!, artworkUrl: null, trackCount: null, durationMs: null,
    mbids: { release: rand() < 0.25 ? MBID(20 + Math.floor(rand() * 2)) : null, releaseGroup: rand() < 0.2 ? MBID(30 + Math.floor(rand() * 2)) : null },
  };
}

function artist(rand: () => number, key: string, library: boolean): MusicArtist {
  return { key, jellyfinId: library ? key : null, external: null, name: ARTISTS[Math.floor(rand() * ARTISTS.length)]!, mbid: rand() < 0.3 ? MBID(Math.floor(rand() * 3)) : null, imageUrl: null };
}

const playlist = (key: string): ExternalMusicPlaylist => ({ key, external: { pluginId: "x", id: key }, title: key, owner: null, trackCount: null, artworkUrl: null });

function many<T>(rand: () => number, max: number, make: (i: number) => T): T[] {
  return Array.from({ length: Math.floor(rand() * (max + 1)) }, (_, i) => make(i));
}

function top(rand: () => number, ext: ShownExternalLists): ExternalMusicTop | null {
  const pick = rand();
  if (pick < 0.2) return null;
  if (pick < 0.45 && ext.tracks[0]) return { kind: "track", track: rand() < 0.5 ? ext.tracks[0] : track(rand, "ext:top", false) };
  if (pick < 0.65) return { kind: "album", album: ext.albums[0] ?? album(rand, "ext:topal", false), tracks: many(rand, 3, (i) => track(rand, `ext:tt${i}`, false)) };
  if (pick < 0.85) return { kind: "artist", artist: ext.artists[0] ?? artist(rand, "ext:topar", false), tracks: many(rand, 3, (i) => track(rand, `ext:ta${i}`, false)) };
  return { kind: "playlist", playlist: ext.playlists[0] ?? playlist("ext:toppl") };
}

function cases(): ParityInput<Input>[] {
  const out: ParityInput<Input>[] = [{ name: "rien du tout", input: { library: null, external: null } }];
  for (let seed = 1; seed <= 60; seed += 1) {
    const rand = seededRandom(seed * 7_919);
    const library: MusicSearchResponse | null = rand() < 0.15 ? null : {
      query: "q", tookMs: 1,
      tracks: many(rand, 6, (i) => track(rand, `jf:t${i}`, true)),
      albums: many(rand, 4, (i) => album(rand, `jf:a${i}`, true)),
      artists: many(rand, 3, (i) => artist(rand, `jf:r${i}`, true)),
      playlists: [],
    };
    const external: ShownExternalLists | null = rand() < 0.1 ? null : {
      top: null,
      tracks: many(rand, 12, (i) => track(rand, `ext:t${i % 9}`, false)),
      albums: many(rand, 5, (i) => album(rand, `ext:a${i % 4}`, false)),
      artists: many(rand, 4, (i) => artist(rand, `ext:r${i % 3}`, false)),
      playlists: many(rand, 3, (i) => playlist(`ext:p${i % 2}`)),
    };
    if (external) external.top = top(rand, external);
    out.push({ name: `recherche n° ${seed}`, input: { library, external } });
  }
  return out;
}

describe("parité — la mise en page d'une recherche d'Octave", () => {
  parityCases("octave/search-layout.cases.json", cases(), ({ library, external }) => {
    const layout = layoutSearch(library, external);
    return { ...layout, empty: isEmptyLayout(layout) };
  });
});
