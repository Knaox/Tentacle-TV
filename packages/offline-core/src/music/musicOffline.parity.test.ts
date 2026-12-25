/**
 * Parité du HORS LIGNE de la musique avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/offline/`) — cas communs
 * `core/parity/octave/offline.cases.json`. Chaque cas EST l'intention envoyée à
 * la porte (`octave.offlineSurface`, `offlineSwitch`, `offlineKept`,
 * `offlinePlayable`, `offlineOrder`, `offlineSync`, `offlineSource`).
 */
import { parityCases } from "@tentacle-tv/core/parity";
import { describe } from "vitest";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { isTrackUnavailable } from "@tentacle-tv/shared/octave";
import type { KeptMusicCollection, KeptMusicTrack } from "../core/musicLibrary";
import { orderDeviceCollections } from "./deviceCollectionOrder";
import { keptToTrack } from "./deviceModel";
import { canKeepTrack, musicOfflineSurface, type MusicOfflineInputs, type MusicOfflineSurface } from "./keepRules";
import { collectionStages, collectionSummary, keptBytes, keptTransfersRunning, ownCopies, type KeptStage } from "./keptProgress";
import { keptSource } from "./keptSources";
import { playableNow, playableQueue } from "./offlinePlayback";
import { offlineSwitchOf, type OfflineSwitchInputs } from "./offlineSwitchRule";
import { readyInWords, serverPacingOf } from "./serverPacing";
import { planSync, type WantedForm } from "./syncPlan";
import { trackState } from "./trackState";


type Intent = { type: string } & Record<string, unknown>;
type Case = { name: string; input: Intent };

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
const pick = <T,>(rand: () => number, list: readonly T[]): T => list[Math.floor(rand() * list.length)] as T;

const lib = (id: string, extra: Partial<MusicTrack> = {}): MusicTrack =>
  ({ key: `jf:${id}`, jellyfinId: id, external: null, title: `T ${id}`, artists: [], album: null, durationMs: 180_000, availability: "library", favorite: false, ...extra }) as unknown as MusicTrack;
const ext = (id: string, extra: Partial<MusicTrack> = {}, pluginId = "demo"): MusicTrack =>
  ({ key: `ext:${pluginId}:${id}`, jellyfinId: null, external: { pluginId, id }, title: `E ${id}`, artists: [], album: null, durationMs: null, availability: "remote", favorite: false, ...extra }) as unknown as MusicTrack;

let fileSeq = 0;
function kept(track: MusicTrack, overrides: Partial<KeptMusicTrack> = {}): KeptMusicTrack {
  fileSeq += 1;
  return {
    fileId: fileSeq, itemId: track.jellyfinId ?? `item-${fileSeq}`, trackKey: track.key, origin: track.jellyfinId ? "library" : "external", variant: "original", preset: null,
    status: "complete", errorCode: null, pausedByUser: false, bytesDone: 4_000_000, expectedSize: 4_000_000, preparing: false, retryAt: null, title: track.title, artist: "Artiste",
    album: "Album", albumKey: null, discNumber: 1, trackNumber: fileSeq, durationMs: track.durationMs, coverRel: null, sourcePath: track.jellyfinId ? null : `/api/plugins/demo/offline/${fileSeq}`,
    trackJson: JSON.stringify(track), createdAt: 1_700_000_000_000 + fileSeq, ...overrides,
  };
}

const TRACKS: [string, MusicTrack][] = [
  ["bibliothèque", lib("a")], ["extension", ext("1")], ["autre extension", ext("1", {}, "other")], ["extension indisponible", ext("2", { unavailable: "notStreamable" })],
  ["extension illisible", ext("3", { playable: "no", playableReason: "region", unavailable: "notStreamable" })], ["en attente avec un identifiant", lib("p", { availability: "pending" })],
];
const STAGES: KeptStage[] = ["none", "waiting", "preparing", "transferring", "complete", "failed"];
const RIGHTS = ["granted", "refused", "legacy", "unknown"] as const;

function surfaces(): Case[] {
  const out: Case[] = [];
  let n = 0;
  for (const native of [true, false]) for (const capability of [true, false]) for (const profileSession of [false, true]) for (const keepRight of RIGHTS) for (const hasContent of [true, false]) {
    n += 1;
    const inputs: MusicOfflineInputs = { native, capability, profileSession, keepRight, hasContent, providerId: n % 3 === 0 ? null : "demo", providerKeep: [true, false, null][n % 3] as boolean | null };
    const [name, track] = TRACKS[n % TRACKS.length] as [string, MusicTrack];
    out.push({ name: `portée n° ${n} — ${keepRight}, ${name}`, input: { type: "offlineSurface", inputs, track, keptStage: STAGES[n % STAGES.length] } });
  }
  out.push({ name: "portée sans titre", input: { type: "offlineSurface", inputs: { native: true, capability: true, profileSession: false, keepRight: "granted", hasContent: false, providerId: "demo", providerKeep: true } } });
  return out;
}

function switches(): Case[] {
  const out: Case[] = [];
  for (const desktop of [true, false]) for (const state of ["checking", "online", "offline-auto", "offline-manual"] as const) for (const profileSession of [false, true]) for (const surfaceVisible of [true, false]) for (const hasPlayable of [true, false]) {
    out.push({ name: `bascule — ${desktop ? "bureau" : "ailleurs"}, ${state}, profil ${profileSession}, porte ${surfaceVisible}, titres ${hasPlayable}`, input: { type: "offlineSwitch", desktop, state, profileSession, surfaceVisible, hasPlayable } });
  }
  return out;
}

const NOW = 1_800_000_000_000;
const STATUSES = ["complete", "complete", "downloading", "queued", "paused", "error", "canceled"] as const;

function someKept(rand: () => number, count: number): KeptMusicTrack[] {
  return Array.from({ length: count }, (_, i) => {
    const track = rand() < 0.5 ? lib(`k${i}`) : ext(`k${i}`);
    const status = pick(rand, STATUSES);
    const size = pick(rand, [null, 0, 1_000_000, 4_000_000]);
    return kept(track, {
      status, pausedByUser: rand() < 0.3, preparing: rand() < 0.4, retryAt: pick(rand, [null, NOW - 5_000, NOW + 90_000, NOW + 7_200_000, NOW + 30_000]),
      expectedSize: size, bytesDone: status === "complete" ? (size ?? 3_000_000) : Math.floor(rand() * 5_000_000),
    });
  });
}

function keptCases(): Case[] {
  const out: Case[] = [];
  for (let seed = 1; seed <= 36; seed += 1) {
    const rand = seededRandom(seed * 2_654_435);
    const tracks = someKept(rand, [0, 1, 2, 4, 7, 12][seed % 6] as number);
    const keys = seed % 4 === 0 ? undefined : [...tracks.filter(() => rand() < 0.7).map((t) => t.trackKey), ...(rand() < 0.4 ? ["jf:absent"] : [])];
    const collections: KeptMusicCollection[] = [
      { key: "playlist:p1", kind: "playlist", title: "P1", subtitle: null, coverItemId: null, trackKeys: tracks.filter(() => rand() < 0.5).map((t) => t.trackKey), updatedAt: 1 },
      { key: "album:a1", kind: "album", title: "A1", subtitle: "S", coverItemId: "c", trackKeys: tracks.filter(() => rand() < 0.3).map((t) => t.trackKey), updatedAt: 2 },
    ];
    out.push({ name: `musique gardée n° ${seed} — ${tracks.length} titres`, input: { type: "offlineKept", tracks, now: NOW, ...(keys ? { keys } : {}), ...(seed % 3 === 0 ? { wholeKept: false } : {}), collections, ...(seed % 2 === 0 ? { wholeKey: "playlist:p1" } : {}) } });
  }
  return out;
}

function playableCases(): Case[] {
  const out: Case[] = [];
  for (let seed = 1; seed <= 30; seed += 1) {
    const rand = seededRandom(seed * 48_271);
    const size = [0, 1, 3, 5, 8][seed % 5] as number;
    const tracks = Array.from({ length: size }, (_, i) => (rand() < 0.5 ? lib(`q${i}`) : ext(`q${i}`)));
    const keptTracks = tracks.filter(() => rand() < 0.6).map((t) => kept(t, { status: pick(rand, ["complete", "complete", "downloading", "error"]) }));
    out.push({ name: `écoute sans réseau n° ${seed} — ${size} titres, ${seed % 3 === 0 ? "en ligne" : "hors ligne"}`, input: { type: "offlinePlayable", tracks, index: Math.floor(rand() * (size + 3)) - 1, offline: seed % 3 !== 0, kept: keptTracks } });
  }
  return out;
}

const ORDERS: Case[] = [
  { name: "ordre : les likés en tête, puis la rubrique, puis le reste", input: { type: "offlineOrder", collections: ["album:x", "playlist:jf:b", "playlist:liked", "playlist:ext:demo:m", "playlist:jf:a", "playlist:unknown"], libraryOrder: ["jf:a", "ext:demo:m", "jf:b"] } },
  { name: "ordre : rubrique vide", input: { type: "offlineOrder", collections: ["playlist:jf:b", "album:x", "playlist:liked"], libraryOrder: [] } },
  { name: "ordre : une clé de rubrique redite garde son premier rang", input: { type: "offlineOrder", collections: ["playlist:jf:a", "playlist:jf:b"], libraryOrder: ["jf:b", "jf:a", "jf:b"] } },
  { name: "ordre : rien de gardé", input: { type: "offlineOrder", collections: [], libraryOrder: ["jf:a"] } },
];

const SURFACES: MusicOfflineSurface[] = [
  { visible: true, library: true, externalFrom: "demo" }, { visible: true, library: true, externalFrom: null }, { visible: true, library: false, externalFrom: null }, { visible: true, library: true, externalFrom: "other" },
];

function syncCases(): Case[] {
  const out: Case[] = [];
  for (let seed = 1; seed <= 48; seed += 1) {
    const rand = seededRandom(seed * 16_807);
    const pool: MusicTrack[] = [...Array.from({ length: 6 }, (_, i) => lib(`s${i}`)), ...Array.from({ length: 6 }, (_, i) => ext(`s${i}`, i === 5 ? { unavailable: "notPublic" } : {}))];
    const keptTracks: KeptMusicTrack[] = [];
    for (const track of pool) {
      if (rand() < 0.55) keptTracks.push(kept(track, { status: pick(rand, STATUSES), variant: pick(rand, ["original", "light"]), preset: pick(rand, [null, "a256"]), ...(rand() < 0.1 ? { trackJson: "{oups" } : {}) }));
      if (rand() < 0.12) keptTracks.push(kept(track, { status: "complete", variant: "light", preset: "a256" }));
    }
    const subset = (p: number) => pool.filter(() => rand() < p).map((t) => t.key);
    const collections: KeptMusicCollection[] = [];
    for (let p = 0; p < 3; p += 1) if (rand() < 0.8) collections.push({ key: `playlist:p${p}`, kind: "playlist", title: `P${p}`, subtitle: null, coverItemId: null, trackKeys: subset(0.4), updatedAt: p });
    if (rand() < 0.5) collections.push({ key: "album:a", kind: "album", title: "A", subtitle: null, coverItemId: null, trackKeys: subset(0.3), updatedAt: 9 });
    for (const k of keptTracks) if (rand() < 0.15) collections.push({ key: `track:${k.trackKey}`, kind: "track", title: k.title, subtitle: null, coverItemId: null, trackKeys: [k.trackKey], updatedAt: 5 });
    const playlists: Record<string, MusicTrack[]> = {};
    for (const c of collections) if (c.kind !== "track" && rand() < 0.7) playlists[c.key] = pool.filter(() => rand() < 0.4);
    const twins: Record<string, MusicTrack> = {};
    for (let i = 0; i < 6; i += 1) {
      const roll = rand();
      if (roll < 0.3) twins[`ext:demo:s${i}`] = lib(`s${i}`);
      else if (roll < 0.4) twins[`ext:demo:s${i}`] = ext(`s${(i + 1) % 6}`);
      else if (roll < 0.45) twins[`ext:demo:s${i}`] = ext(`s${i}`);
    }
    const wanted: [string, WantedForm][] = pool.filter((t) => t.jellyfinId && rand() < 0.3).map((t) => [t.key, { variant: pick(rand, ["original", "light"]), preset: pick(rand, [null, "a256", "a128"]) }]);
    out.push({ name: `tenue à jour n° ${seed} — ${keptTracks.length} copies, ${collections.length} collections`, input: { type: "offlineSync", kept: keptTracks, collections, playlists, twins, wanted, surface: SURFACES[seed % SURFACES.length] } });
  }
  return out;
}

const SOURCES: Case[] = [
  { name: "source : bibliothèque", input: { type: "offlineSource", kept: kept(lib("abc")), userId: "u1" } },
  { name: "source : extension, fichier local", input: { type: "offlineSource", kept: kept(ext("yt1")), userId: "u1", localUri: "file:///music/1.opus" } },
  { name: "source : extension sans chemin du serveur", input: { type: "offlineSource", kept: kept(ext("yt2"), { sourcePath: null, expectedSize: null, durationMs: null }), userId: "u2" } },
  { name: "source : pochette locale", input: { type: "offlineSource", kept: kept(lib("cov"), { coverRel: "covers/1.jpg" }), userId: "u1", localCover: "tentacle://covers/1.jpg" } },
  { name: "source : pochette locale sans fichier sur le disque", input: { type: "offlineSource", kept: kept(lib("cov2")), userId: "u1", localCover: "tentacle://covers/2.jpg" } },
  { name: "source : fiche illisible, refaite des colonnes", input: { type: "offlineSource", kept: kept(lib("bad"), { trackJson: "{oups", artist: null, album: "" }), userId: "u1" } },
  { name: "source : fiche d'un autre titre, refaite des colonnes", input: { type: "offlineSource", kept: kept(ext("old"), { trackJson: JSON.stringify(ext("new")), artist: "Quelqu'un", album: "Quelque part" }), userId: "u1" } },
  { name: "source : fiche qui n'est pas un objet", input: { type: "offlineSource", kept: kept(lib("arr"), { trackJson: "[1]" }), userId: "u1" } },
];

/** L'arrivée d'un titre dans Jellyfin (10/12) : la copie venue de l'extension garde sa place tant que l'autre n'est pas complète. */
function arrivals(): Case[] {
  const track = (key: string): MusicTrack => {
    const library = key.startsWith("jf:");
    const [, pluginId, ...id] = key.split(":");
    return {
      key, jellyfinId: library ? key.slice(3) : null, external: library ? null : { pluginId, id: id.join(":") }, title: key, artists: [], album: null, durationMs: 180_000,
      availability: library ? "library" : "remote", favorite: false,
    } as unknown as MusicTrack;
  };
  let fileId = 899;
  const copy = (key: string, status: KeptMusicTrack["status"] = "complete"): KeptMusicTrack => {
    fileId += 1;
    return kept(track(key), { fileId, itemId: track(key).jellyfinId ?? key, status, trackNumber: 1, sourcePath: null, createdAt: 1_700_000_000_000 });
  };
  const YT = "ext:demo:ytm:t:x";
  const IMPORTED = "ext:demo:imp:r";
  const arrival = (name: string, away: string, copies: KeptMusicTrack[], twins: Record<string, MusicTrack>): Case => ({
    name: `arrivée dans Jellyfin (10/12) — ${name}`,
    input: {
      type: "offlineSync", kept: copies,
      collections: [{ key: "playlist:jf:p1", kind: "playlist", title: "P1", subtitle: null, coverItemId: null, trackKeys: ["jf:a", away, "jf:b"], updatedAt: 0 }],
      playlists: { "playlist:jf:p1": ["jf:a", "jf:z", "jf:b"].map(track) }, twins, wanted: [], surface: SURFACES[0],
    },
  });
  return [
    arrival("la copie d'ailleurs reste tant que la version Jellyfin n'est pas complète", YT, [copy("jf:a"), copy(YT), copy("jf:z", "downloading"), copy("jf:b")], { [YT]: track("jf:z") }),
    arrival("complète, elle prend la place", YT, [copy("jf:a"), copy(YT), copy("jf:z"), copy("jf:b")], { [YT]: track("jf:z") }),
    arrival("playlist importée, copie gardée sous sa fiche d'hier", IMPORTED, [copy("jf:a"), copy(IMPORTED), copy("jf:b")], { [IMPORTED]: track(YT), [YT]: track("jf:z") }),
  ];
}

const INPUTS: Case[] = [...surfaces(), ...switches(), ...keptCases(), ...playableCases(), ...ORDERS, ...syncCases(), ...SOURCES, ...arrivals()];

function answer(intent: Intent): unknown {
  const i = intent as unknown as Record<string, never>;
  switch (intent.type) {
    case "offlineSurface": {
      const surface = musicOfflineSurface(i.inputs);
      const track = intent.track as MusicTrack | undefined;
      return {
        surface, canKeep: track ? canKeepTrack(track, surface) : null,
        trackState: track ? trackState({ availability: track.availability, jellyfinId: track.jellyfinId, keptStage: (intent.keptStage as KeptStage | undefined) ?? "none", unavailable: isTrackUnavailable(track) }) : null,
      };
    }
    case "offlineSwitch": return { kind: offlineSwitchOf(intent as unknown as OfflineSwitchInputs) };
    case "offlineKept": {
      const tracks = intent.tracks as KeptMusicTrack[];
      const byKey = new Map(tracks.map((t) => [t.trackKey, t]));
      const pacing = serverPacingOf(tracks, i.now);
      const keys = intent.keys as string[] | undefined;
      const wholeKey = intent.wholeKey as string | undefined;
      return {
        bytes: keptBytes(tracks), transfersRunning: keptTransfersRunning(tracks), pacing, ready: pacing.readyInMs !== null ? readyInWords(pacing.readyInMs) : null,
        collection: keys ? { summary: collectionSummary(keys, byKey, (intent.wholeKept as boolean | undefined) ?? true), stages: collectionStages(keys, byKey), ownFileIds: wholeKey ? ownCopies(keys, byKey, i.collections, wholeKey).map((c) => c.fileId) : null } : null,
      };
    }
    case "offlinePlayable": {
      const tracks = intent.tracks as MusicTrack[];
      const byKey = new Map((intent.kept as KeptMusicTrack[]).map((t) => [t.trackKey, t]));
      const queue = playableQueue(tracks, i.index, i.offline, byKey);
      return { tracks: queue?.tracks ?? null, index: queue?.index ?? null, playable: tracks.map((t) => playableNow(t.key, i.offline, byKey)) };
    }
    case "offlineOrder": return orderDeviceCollections((intent.collections as string[]).map((key, index) => ({ key, index })), i.libraryOrder).map((c) => c.index);
    case "offlineSync": {
      const surface = intent.surface as MusicOfflineSurface;
      return planSync({
        kept: i.kept, collections: i.collections, playlists: new Map(Object.entries(intent.playlists as Record<string, MusicTrack[]>)), twins: new Map(Object.entries(intent.twins as Record<string, MusicTrack>)),
        wanted: new Map(intent.wanted as [string, WantedForm][]), canKeep: (track) => canKeepTrack(track, surface),
      });
    }
    default: {
      const k = intent.kept as KeptMusicTrack;
      return { source: keptSource(k, i.userId, (intent.localUri as string | undefined) ?? null), track: keptToTrack(k, () => (intent.localCover as string | undefined) ?? null) };
    }
  }
}

describe("hors ligne de la musique — parité", () => {
  parityCases("octave/offline.cases.json", INPUTS, answer);
});
