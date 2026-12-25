/**
 * Parité de la GARDE de la musique avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/offline/keep_items.rs`, `device_model.rs`) — cas communs
 * `core/parity/octave/offline-keep.cases.json`. Chaque cas EST l'intention envoyée à la porte
 * (`octave.offlineKeepItems`, `octave.offlineDevice`).
 *
 * `trackJson` est rendu RELU (`JSON.parse`) : le cœur range les clés d'un objet, JavaScript garde
 * leur ordre d'insertion — la fiche n'est jamais relue que par `JSON.parse` (`keptToTrack`).
 */
import { parityCases } from "@tentacle-tv/core/parity";
import { describe } from "vitest";
import type { MusicOfflineTrackPlan, MusicTrack } from "@tentacle-tv/shared/music";
import type { KeptMusicCollection, KeptMusicTrack } from "../core/musicLibrary";
import { deviceModel } from "./deviceModel";
import { externalKeepPath, keepItemsFor, libraryIdsOf } from "./keepItems";
import { trackFraction, trackStage } from "./keptProgress";
import { bytesOnDisk, collectionBytes } from "./keptStorage";
import { keptTrack, musicTrack } from "./testing/fixtures";

type Intent = { type: string } & Record<string, unknown>;
type Case = { name: string; input: Intent };

const routeUrl = (p: { pluginId: string }, path: string) => `/api/plugins/${encodeURIComponent(p.pluginId)}${path}`;
const ext = (plugin: string, id: string, extra: Partial<MusicTrack> = {}) => musicTrack(`ext:${plugin}:${id}`, { external: { pluginId: plugin, id }, ...extra });

const plan = (id: string, extra: Partial<MusicOfflineTrackPlan> = {}): MusicOfflineTrackPlan => ({
  id, variant: "original", preset: null, path: `/Items/${id}/Download`, container: "flac", expectedSize: 9_000_000, estimatedSize: 9_000_000, ...extra,
});

const ARTWORKS = [null, "/api/music/artwork/aa", "//evil/api/x", "/api//x", "https://img.example/a.jpg", "https://img.example/a.jpg?api_key=1", "https://img.example/b.jpg&Token=2", `https://img.example/${"x".repeat(600)}`, "http://img.example/c.jpg"];

const TRACKS: MusicTrack[] = [
  musicTrack("jf:AA-11", { artworkUrl: "/api/music/artwork/aa" }),
  musicTrack("jf:bb", { album: { title: "Album B", mbid: "mb-b", jellyfinId: null }, artists: [{ name: "Un", mbid: null, jellyfinId: null }, { name: "Deux", mbid: null, jellyfinId: null }] }),
  musicTrack("jf:cc", { album: { title: "Album C", mbid: null, jellyfinId: "alb-c" }, artists: [] }),
  musicTrack("jf:dd", { album: { title: "Album D", mbid: null, jellyfinId: null }, durationMs: null, trackNumber: null, discNumber: null }),
  musicTrack("jf:pending", { availability: "pending" }),
  musicTrack("jf:nope"),
  ext("sillon", "ytm:t:1", { artworkUrl: "https://img.example/a.jpg", durationMs: 200_500 }),
  ext("sillon", "ytm:t:2", { durationMs: null }),
  ext("sillon", "imp 3/é", { artworkUrl: "/api/plugins/sillon/art/3" }),
  ext("autre", "1"),
  ext("sillon", "lost", { unavailable: "notStreamable" }),
  ext("sillon", "region", { playable: "no", playableReason: "region", unavailable: "notStreamable" } as Partial<MusicTrack>),
  musicTrack("jf:gone", { unavailable: "notStreamable" } as Partial<MusicTrack>),
];

const PLANS = [plan("aa11", { variant: "light", preset: "a256", path: "/api/downloads/light/aa11?preset=a256", container: "m4a", expectedSize: null, estimatedSize: 1000 }), plan("bb"), plan("cc", { container: "audio" }), plan("dd"), plan("gone")];

function keepItemCases(): Case[] {
  const out: Case[] = [];
  const externals = [null, { pluginId: "sillon", route: "/music/offline" }, { pluginId: "autre", route: "/off" }];
  for (const [n, external] of externals.entries()) {
    out.push({ name: `lot n° ${n} — tous les titres`, input: { type: "offlineKeepItems", tracks: TRACKS, plans: [{ tracks: PLANS, refused: [] }], ...(external ? { external } : {}) } });
    out.push({ name: `lot n° ${n} — plan en deux réponses`, input: { type: "offlineKeepItems", tracks: TRACKS.slice(0, 6), plans: [{ tracks: PLANS.slice(0, 2), refused: [] }, { tracks: PLANS.slice(2), refused: ["nope"] }], ...(external ? { external } : {}) } });
  }
  for (const [n, artworkUrl] of ARTWORKS.entries()) {
    out.push({ name: `pochette n° ${n} — bibliothèque et extension`, input: { type: "offlineKeepItems", tracks: [musicTrack("jf:bb", { artworkUrl }), ext("sillon", `art${n}`, { artworkUrl })], plans: [{ tracks: PLANS, refused: [] }], external: { pluginId: "sillon", route: "/music/offline" } } });
  }
  out.push({ name: "lot vide", input: { type: "offlineKeepItems", tracks: [], plans: [] } });
  return out;
}

const TJ = (track: MusicTrack) => JSON.stringify(track);
let seq = 0;
const copy = (track: MusicTrack, extra: Partial<KeptMusicTrack> = {}): KeptMusicTrack => (seq += 1, keptTrack(track.key, { fileId: seq, title: track.title, trackJson: TJ(track), bytesDone: 1_000 * seq, ...extra }));

function deviceCases(): Case[] {
  seq = 0;
  const a = musicTrack("jf:a", { artworkUrl: "/api/music/artwork/a" });
  const b = musicTrack("jf:b");
  const c = ext("sillon", "c");
  const kept: KeptMusicTrack[] = [
    copy(a, { coverRel: "covers/a.jpg" }), copy(b, { status: "downloading", bytesDone: 50 }), copy(c, { status: "canceled" }),
    copy(musicTrack("jf:d"), { status: "error" }), copy(b, { status: "complete" }), copy(musicTrack("jf:e"), { trackJson: "{oups", artist: "X", album: "Y" }),
  ];
  const collections: KeptMusicCollection[] = [
    { key: "album:jf:al", kind: "album", title: "Album", subtitle: "Artiste", coverItemId: null, trackKeys: ["jf:a", "jf:b", "jf:absent"], updatedAt: 1 },
    { key: "playlist:jf:p", kind: "playlist", title: "P", subtitle: null, coverItemId: null, trackKeys: ["jf:e", "jf:d", "ext:sillon:c", "jf:a"], updatedAt: 2 },
    { key: "track:jf:d", kind: "track", title: "D", subtitle: null, coverItemId: null, trackKeys: ["jf:d"], updatedAt: 3 },
    { key: "playlist:empty", kind: "playlist", title: "Vide", subtitle: null, coverItemId: null, trackKeys: ["jf:zz"], updatedAt: 4 },
  ];
  const out: Case[] = [];
  for (const completeOnly of [false, true]) for (const coverPrefix of [undefined, "file:///data/downloads/"]) {
    out.push({ name: `appareil — complets ${completeOnly}, pochette ${coverPrefix ?? "aucune"}`, input: { type: "offlineDevice", kept, collections, completeOnly, ...(coverPrefix ? { coverPrefix } : {}), keys: ["jf:a", "jf:b", "jf:absent", "ext:sillon:c"], fileIds: [1, 3, 4] } });
  }
  out.push({ name: "appareil — renommage vers une copie d'hier", input: { type: "offlineDevice", kept, collections, completeOnly: false, aliases: { "jf:zz": "jf:a" } } });
  out.push({ name: "appareil — rien de gardé", input: { type: "offlineDevice", kept: [], collections: [], completeOnly: false } });
  return out;
}

const INPUTS: Case[] = [...keepItemCases(), ...deviceCases()];

const parsedJson = <T extends { trackJson: string }>(item: T) => ({ ...item, trackJson: JSON.parse(item.trackJson) as unknown });

function answer(intent: Intent): unknown {
  const i = intent as unknown as Record<string, never>;
  if (intent.type === "offlineKeepItems") {
    const tracks = intent.tracks as MusicTrack[];
    const plans = new Map<string, MusicOfflineTrackPlan>();
    for (const response of intent.plans as { tracks: MusicOfflineTrackPlan[] }[]) for (const p of response.tracks) plans.set(p.id, p);
    const external = intent.external as { pluginId: string; route: string } | undefined;
    const path = externalKeepPath(external ? { pluginId: external.pluginId, music: { offline: external.route } } : null, routeUrl);
    return { ids: libraryIdsOf(tracks), items: keepItemsFor(tracks, plans, path).map(parsedJson) };
  }
  const kept = intent.kept as KeptMusicTrack[];
  const prefix = intent.coverPrefix as string | undefined;
  const aliases = (intent.aliases ?? {}) as Record<string, string>;
  const model = deviceModel(kept, i.collections, (rel) => (prefix ? `${prefix}${rel}` : null), {
    completeOnly: i.completeOnly,
    resolve: (key) => (aliases[key] ? kept.find((k) => k.trackKey === aliases[key]) : undefined),
  });
  const byKey = new Map(kept.map((k) => [k.trackKey, k]));
  const keys = intent.keys as string[] | undefined;
  const fileIds = intent.fileIds as number[] | undefined;
  return {
    model,
    marks: Object.fromEntries([...byKey].map(([key, k]) => [key, { stage: trackStage(k), fraction: trackFraction(k) }])),
    collectionBytes: keys ? collectionBytes(keys, byKey) : null,
    freedBytes: fileIds ? bytesOnDisk(kept.filter((k) => fileIds.includes(k.fileId))) : null,
  };
}

describe("garde de la musique — parité", () => {
  parityCases("octave/offline-keep.cases.json", INPUTS, answer);
});
