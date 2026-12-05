/**
 * Octave — les CANDIDATS de la bibliothèque pour une suggestion, selon les goûts du compte : les artistes et les
 * genres des graines, ses cœurs, ses écoutes, les artistes qui comptent pour lui — et de quoi ne jamais s'arrêter
 * (un échantillon de la bibliothèque). Chaque ligne passe par les droits du compte (`visibleRows`).
 */

import { libraryTrackKey } from "../contract/musicKeys";
import { rowsByIds } from "../index/indexQueries";
import type { IndexRow } from "../index/indexTypes";
import { mainArtistId, rankArtists } from "../view/homeForYouRules";
import { visibleInOrder, visibleRows, type UserView } from "../view/viewContext";
import { genresOfTracks, playedByAccount, randomTracks, trackIdsOfGenres, tracksCreditedToAny } from "./suggestQueries";
import { mergeCandidates, seedRecency, trackIdentity, WEIGHTS, type Candidate } from "./suggestRules";

/** Les artistes des graines dont on lit les titres (les plus pesants), et ceux du goût du compte. */
const SEED_ARTISTS = 8;
const TASTE_ARTISTS = 4;
const ARTIST_TRACKS = 400;
/** Les dernières graines disent le genre du moment. */
const GENRE_SEEDS = 12;
const GENRES = 3;
const GENRE_TRACKS = 80;
const FILLER_TRACKS = 60;

export function libraryCandidate(row: IndexRow, weight: number): Candidate<IndexRow> {
  const first = row.artists[0]?.name ?? row.albumArtist;
  return {
    item: row,
    key: libraryTrackKey(row.id),
    identity: trackIdentity(row.name, first),
    artist: mainArtistId(row) ?? (first ? `n:${first.toLowerCase()}` : null),
    album: row.albumId,
    weight,
  };
}

/**
 * Un titre que Jellyfin n'a pas encore LU (ni artiste, ni album : son nom est encore celui du fichier) ne se
 * suggère pas — il reviendra une fois relu (`index/orphanReread.ts`).
 */
const tracksOnly = (rows: readonly IndexRow[]) => rows.filter((r) => r.kind === "track" && (r.artists.length > 0 || r.albumArtist !== null || r.albumId !== null));

/** Les artistes des graines, pesés par la récence de leur graine (les plus pesants d'abord). */
export function seedArtistWeights(seeds: readonly IndexRow[]): Map<string, number> {
  const weights = new Map<string, number>();
  seeds.forEach((row, index) => {
    const recency = seedRecency(index, seeds.length);
    for (const artist of row.artists) {
      if (artist.id) weights.set(artist.id, Math.max(weights.get(artist.id) ?? 0, recency));
    }
  });
  return new Map([...weights.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).slice(0, SEED_ARTISTS));
}

/**
 * Tout ce que la bibliothèque peut proposer à ce compte après ces graines, chaque titre avec son poids (les raisons
 * s'ajoutent). Jellyfin muet : l'index suffit (artistes des graines, cœurs, échantillon).
 */
export async function libraryCandidates(view: UserView, seeds: readonly IndexRow[]): Promise<Candidate<IndexRow>[]> {
  if (view.access.mode === "none") return [];
  const libraryId = view.access.libraryId;
  const seedArtists = seedArtistWeights(seeds);
  const genreSeeds = seeds.slice(-GENRE_SEEDS).map((r) => r.id);

  const [played, favoriteRows, genres, filler] = await Promise.all([
    playedByAccount(view.userId, libraryId),
    rowsByIds([...view.favorites]).then((rows) => visibleRows(view, rows.values())),
    genreSeeds.length > 0 ? genresOfTracks(view.userId, genreSeeds) : Promise.resolve([]),
    randomTracks(FILLER_TRACKS).then((rows) => visibleRows(view, rows)),
  ]);
  const [recent, most, genreIds] = await Promise.all([
    visibleInOrder(view, played.recent),
    visibleInOrder(view, played.most),
    trackIdsOfGenres(view.userId, libraryId, genres.slice(0, GENRES), GENRE_TRACKS),
  ]);
  const favoriteTracks = tracksOnly(favoriteRows);
  const favoriteArtists = new Set(favoriteRows.filter((r) => r.kind === "artist").map((r) => r.id));
  const tasteArtists = rankArtists({ recent, most, favoriteTracks, favoriteArtists })
    .filter((id) => !seedArtists.has(id))
    .slice(0, TASTE_ARTISTS);

  const [credited, genreRows] = await Promise.all([
    tracksCreditedToAny([...seedArtists.keys(), ...tasteArtists], ARTIST_TRACKS).then((rows) => visibleRows(view, rows)),
    visibleInOrder(view, genreIds),
  ]);
  const taste = new Set(tasteArtists);
  const byArtist: Candidate<IndexRow>[] = [];
  for (const row of tracksOnly(credited)) {
    let weight = 0;
    for (const artist of row.artists) {
      if (!artist.id) continue;
      weight = Math.max(weight, (seedArtists.get(artist.id) ?? 0) * WEIGHTS.seedArtist, taste.has(artist.id) ? WEIGHTS.tasteArtist : 0);
    }
    if (weight > 0) byArtist.push(libraryCandidate(row, weight));
  }
  return mergeCandidates([
    byArtist,
    tracksOnly(genreRows).map((row) => libraryCandidate(row, WEIGHTS.seedGenre)),
    favoriteTracks.map((row) => libraryCandidate(row, WEIGHTS.favorite)),
    tracksOnly(most).map((row) => libraryCandidate(row, WEIGHTS.mostPlayed)),
    tracksOnly(recent).map((row) => libraryCandidate(row, WEIGHTS.recent)),
    tracksOnly(filler).map((row) => libraryCandidate(row, WEIGHTS.filler)),
  ]);
}
