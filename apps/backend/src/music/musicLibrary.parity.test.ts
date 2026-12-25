/**
 * Parité des règles PURES de la bibliothèque musicale avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/library/`) : ce que le serveur fait
 * d'un élément de Jellyfin, d'une playlist, d'un ordre de playlist et d'un
 * curseur — pour que le mode direct rende exactement les mêmes objets. Cas
 * communs `core/parity/octave/library-*.cases.json`.
 */
import { parityCases } from "@tentacle-tv/core/parity";
import { describe, vi } from "vitest";

// Les règles éprouvées ici sont PURES, mais leurs fichiers importent (pour d'autres fonctions) la base du
// serveur. Le client Prisma n'est pas généré partout où ce test passe (`pnpm install --ignore-scripts`) : une
// doublure vide suffit, rien ne s'en sert.
vi.mock("@prisma/client", () => ({ PrismaClient: class {}, Prisma: {} }));

import { formatOf, rowFromItem } from "./jellyfin/itemMapping";
import type { JfItem } from "./jellyfin/musicJellyfin";
import { toAlbum, toArtist, toTrack } from "./model/toMusic";
import type { JfPlaylist } from "./playlists/playlistJellyfin";
import { insertedOrder, movedOrder, planRewrite, reorderedOrder, type PlaylistEntryRef } from "./playlists/playlistOrder";
import { toPlaylist } from "./view/playlistViews";
import { clampLimit, nextCursor, parseCursor } from "./view/viewContext";


const ID = "3F2504E0-4F89-11D3-9A0C-0305E82C3301";
const ALBUM = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ARTIST = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const MB = (n: number) => `0000000${n}-0000-4000-8000-00000000000${n}`;

const flac = { Container: "FLAC", Size: 31_415_926, Bitrate: 2_800_000, MediaStreams: [{ Type: "Video", Codec: "mjpeg" }, { Type: "Audio", Codec: "FLAC", SampleRate: 96_000, BitDepth: 24, BitRate: 2_750_000, Channels: 2 }] };
const audio: JfItem = {
  Id: ID, Type: "Audio", Name: "Été indien", SortName: "ete indien", Album: "Les étés", AlbumId: ALBUM.toUpperCase(), AlbumArtist: "Joe", AlbumArtists: [{ Id: ARTIST, Name: "Joe" }],
  ArtistItems: [{ Id: ARTIST, Name: "Joe" }, { Name: "" }, { Id: "CCCCCCCC-CCCC-CCCC-CCCC-CCCCCCCCCCCC", Name: "Invité" }], ProductionYear: 1975, IndexNumber: 3, ParentIndexNumber: 1,
  RunTimeTicks: 2_712_345_678, ProviderIds: { MusicBrainzRecording: MB(1).toUpperCase(), MusicBrainzAlbum: MB(2), MusicBrainzReleaseGroup: MB(3), MusicBrainzArtist: `${MB(4)}/${MB(5)}`, MusicBrainzAlbumArtist: MB(6) },
  MediaSources: [flac], ImageTags: {}, AlbumPrimaryImageTag: "tag album/é", DateCreated: "2026-10-01T10:00:00.0000000Z", NormalizationGain: -7.25, UserData: { IsFavorite: true, PlayCount: 4 },
};

interface MappingInput { item: unknown; favorites: string[]; artistMbids: Record<string, string> }
const fav = ID.replace(/-/g, "").toLowerCase();
const item = (name: string, value: unknown, favorites: string[] = [], artistMbids: Record<string, string> = {}) => ({ name, input: { item: value, favorites, artistMbids } });
const MAPPINGS: { name: string; input: MappingInput }[] = [
  item("titre entier, favori, pochette de l'album", audio, [fav]),
  item("titre non favori, MBID d'artiste complété par l'élément", { ...audio, ProviderIds: { MusicBrainzRecording: MB(1) } }, [], { [ARTIST]: MB(7), cccccccccccccccccccccccccccccccc: MB(8) }),
  item("pochette propre au titre", { ...audio, ImageTags: { Primary: "propre" } }),
  item("sans pochette", { ...audio, ImageTags: undefined, AlbumPrimaryImageTag: undefined }),
  item("enregistrement rangé dans MusicBrainzTrack (Jellyfin d'avant)", { ...audio, ProviderIds: { MusicBrainzTrack: MB(9), MusicBrainzArtist: "pas-un-mbid" } }),
  item("sans identifiants", { ...audio, ProviderIds: undefined }),
  item("crédit vide : les artistes de l'album", { ...audio, ArtistItems: [] }),
  item("ni crédit ni artistes d'album", { ...audio, ArtistItems: undefined, AlbumArtists: undefined, AlbumArtist: undefined }),
  item("sans album", { ...audio, Album: undefined, AlbumId: undefined }),
  item("album au nom vide", { ...audio, Album: "" }),
  item("durée nulle, numéros absents", { ...audio, RunTimeTicks: 0, IndexNumber: undefined, ParentIndexNumber: undefined, ProductionYear: undefined }),
  item("durée arrondie à la moitié", { ...audio, RunTimeTicks: 15_000 }),
  item("DSD : fréquence huit fois plus haute, un bit", { ...audio, MediaSources: [{ Container: "dsf", MediaStreams: [{ Type: "Audio", Codec: "dsd_lsbf_planar", SampleRate: 352_800, BitDepth: 8, Channels: 2 }] }] }),
  item("PCM dans un AIFF", { ...audio, MediaSources: [{ Container: "AIFF", Bitrate: 1_411_200, MediaStreams: [{ Type: "Audio", Codec: "pcm_s16be", SampleRate: 44_100, BitDepth: 16 }] }] }),
  item("PCM dans un WAV", { ...audio, MediaSources: [{ Container: "wav", MediaStreams: [{ Type: "Audio", Codec: "pcm_s24le", SampleRate: 0 }] }] }),
  item("WavPack", { ...audio, MediaSources: [{ MediaStreams: [{ Type: "Audio", Codec: "wv" }] }] }),
  item("MP3 : avec perte", { ...audio, MediaSources: [{ Container: "mp3", Size: 4_000_000, MediaStreams: [{ Type: "Audio", Codec: "mp3", BitRate: 320_000, Channels: 2, SampleRate: 44_100 }] }] }),
  item("flux audio sans codec", { ...audio, MediaSources: [{ Container: "x", MediaStreams: [{ Type: "Audio" }] }] }),
  item("aucun flux audio", { ...audio, MediaSources: [{ Container: "x", MediaStreams: [{ Type: "Video", Codec: "h264" }] }] }),
  item("aucune source", { ...audio, MediaSources: [] }),
  item("album", { Id: ALBUM, Type: "MusicAlbum", Name: "Les étés", AlbumArtist: "Joe", AlbumArtists: [{ Id: ARTIST, Name: "Joe" }, { Id: ID, Name: "Autre" }], ProductionYear: 1975, ChildCount: 12, RunTimeTicks: 24_000_000_000, IndexNumber: 4, ProviderIds: { MusicBrainzAlbum: MB(2), MusicBrainzReleaseGroup: MB(3), MusicBrainzAlbumArtist: `${MB(6)}/x`, MusicBrainzArtist: MB(4) }, ImageTags: { Primary: "pochette" } }, [ALBUM]),
  item("album sans rien", { Id: ALBUM, Type: "MusicAlbum" }),
  item("artiste", { Id: ARTIST.toUpperCase(), Type: "MusicArtist", Name: "Joe", ProviderIds: { MusicBrainzArtist: MB(4), MusicBrainzAlbum: MB(2) }, ImageTags: { Primary: "portrait" } }, [ARTIST]),
  item("artiste sans MBID ni image", { Id: ARTIST, Type: "MusicArtist", Name: "Joe" }),
  item("playlist : pas de la musique", { Id: ID, Type: "Playlist", Name: "P" }),
  item("dossier", { Id: ID, Type: "Folder" }),
  item("sans type", { Id: ID, Name: "x" }),
  item("sans identifiant", { Type: "Audio", Name: "x" }),
];

const PLAYLISTS: { name: string; input: unknown }[] = [
  { name: "playlist à soi, favorite, image posée", input: { Id: ID, Type: "Playlist", Name: "Route", ChildCount: 42, CumulativeRunTimeTicks: 98_765_432_100, RunTimeTicks: 1, CanDelete: true, ImageTags: { Primary: "img" }, UserData: { IsFavorite: true } } },
  { name: "playlist d'un autre, sans image", input: { Id: ALBUM, Name: "Partagée", ChildCount: 3, RunTimeTicks: 30_000_000, CanDelete: false, UserData: { IsFavorite: false } } },
  { name: "playlist vide, sans nom", input: { Id: ALBUM } },
  { name: "lue pour un membre : ni modifiable, ni favori de Jellyfin", input: { Id: ALBUM, Name: "Reçue", CanDelete: true, TentacleReaderId: ARTIST, UserData: { IsFavorite: true } } },
];

function seededRandom(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

interface OrderInput { current: PlaylistEntryRef[]; insert: string[]; position: number | null; move: string; newIndex: number; reorder: string[]; desired: string[] }
function orders(): { name: string; input: OrderInput }[] {
  const out: { name: string; input: OrderInput }[] = [];
  for (let seed = 1; seed <= 80; seed += 1) {
    const rand = seededRandom(seed * 9_973);
    const size = [0, 1, 2, 4, 7, 15][seed % 6] as number;
    const current = Array.from({ length: size }, (_, i) => ({ entryId: `e${i}`, itemId: `i${i}` }));
    const pick = () => `i${Math.floor(rand() * (size + 3))}`;
    const shuffled = [...current].sort(() => rand() - 0.5);
    out.push({
      name: `ordre de playlist n° ${seed} — ${size} entrées`,
      input: {
        current, insert: Array.from({ length: Math.floor(rand() * 4) }, pick), position: [null, 0, 1, 2.7, -3, 99][seed % 6] as number | null, move: `e${Math.floor(rand() * (size + 1))}`,
        newIndex: Math.floor(rand() * (size + 2)) - 1, reorder: [...shuffled.filter(() => rand() < 0.8).map((e) => e.entryId), "e-absente"], desired: shuffled.filter(() => rand() < 0.9).map((e) => e.itemId).concat(rand() < 0.3 ? ["i-nouveau"] : []),
      },
    });
  }
  return out;
}

const PAGES = [
  { cursor: "0", limit: "20", offset: 0, taken: 20, total: 20 }, { cursor: "1e", limit: "500", offset: 50, taken: 50, total: 101 }, { cursor: "zzzzzzzz", limit: "0", offset: 0, taken: 0, total: 0 },
  { cursor: "zzzzzzzzz", limit: "-5", offset: 100, taken: 0, total: 100 }, { cursor: "1E", limit: "abc", offset: 9000, taken: 200, total: 9001 }, { cursor: "", limit: "12.9", offset: 0, taken: 1, total: 2 },
  { cursor: 12, limit: 7.8, offset: 35, taken: 1, total: 36 }, { cursor: null, limit: null, offset: 35, taken: 1, total: 37 }, { cursor: "a-b", limit: " 25 rangs", offset: 0, taken: 50, total: 9000 },
].map((input, i) => ({ name: `page n° ${i + 1}`, input }));

describe("bibliothèque musicale — parité", () => {
  parityCases("octave/library-mapping.cases.json", MAPPINGS, ({ item: raw, favorites, artistMbids }) => {
    const row = rowFromItem(raw as JfItem);
    const ctx = { favorites: new Set(favorites), artistMbids: new Map(Object.entries(artistMbids)) };
    return {
      kind: row?.kind ?? null,
      track: row?.kind === "track" ? toTrack(row, ctx) : null,
      album: row?.kind === "album" ? toAlbum(row, ctx) : null,
      artist: row?.kind === "artist" ? toArtist(row, ctx.favorites) : null,
      artistBefore: row?.kind === "artist" ? toArtist(row) : null,
      format: formatOf((raw as JfItem).MediaSources?.[0]),
      sizeBytes: row?.sizeBytes ?? null,
      normalizationGain: row?.normalizationGain ?? null,
    };
  });

  parityCases("octave/library-playlists.cases.json", PLAYLISTS, (input) => toPlaylist(input as JfPlaylist));

  parityCases("octave/library-order.cases.json", orders(), (input) => {
    const inserted = insertedOrder(input.current, input.insert, input.position ?? undefined);
    return {
      inserted, insertPlan: planRewrite(input.current, inserted), moved: movedOrder(input.current, input.move, input.newIndex),
      reordered: reorderedOrder(input.current, input.reorder), plan: planRewrite(input.current, input.desired),
    };
  });

  parityCases("octave/library-paging.cases.json", PAGES, (input) => ({
    offset: parseCursor(input.cursor), limit: clampLimit(input.limit, 50, 200), next: nextCursor(input.offset, input.taken, input.total),
  }));
});
