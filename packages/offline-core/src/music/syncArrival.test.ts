/**
 * Damien, 10/12 (bureau 1.50.0, mobile 1.40.0) : un titre hors bibliothèque ajouté à une playlist se joue et se garde
 * depuis l'extension ; dès que l'extension le fait entrer dans Jellyfin, il DISPARAISSAIT de la playlist gardée. La
 * playlist relue cite l'élément Jellyfin : la collection passait aussitôt à sa clé, que l'appareil n'a pas encore (la
 * playlist gardée ne montre que les titres dont la copie est là). La copie d'ailleurs reste à SA place jusqu'à ce que la
 * version Jellyfin soit complète, puis elle lui cède sa place — playlist ordinaire ou importée, gardée entière ou titre
 * seul. Même règle au moteur : `core/…/octave/offline/sync_arrival_tests.rs`.
 */

import { describe, expect, it } from "vitest";
import type { KeptMusicCollection, KeptMusicTrack } from "../core/musicLibrary";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { holdKey, planSync, type SyncInputs } from "./syncPlan";
import { twinsInPlaylists } from "./syncTwins";

const SONG = { title: "Aube", artists: [{ name: "Nova", mbid: null, jellyfinId: null }], durationMs: 200_000 };

function track(key: string, partial: Partial<MusicTrack> = {}): MusicTrack {
  const library = key.startsWith("jf:");
  return {
    key, jellyfinId: library ? key.slice(3) : null, external: library ? null : { pluginId: "musique", id: key.split(":").slice(2).join(":") },
    title: key, artists: [], album: null, durationMs: 1000, trackNumber: null, discNumber: null, year: null, artworkUrl: null,
    mbids: { recording: null, release: null, releaseGroup: null, artists: [] }, availability: library ? "library" : "remote", format: null, favorite: false,
    ...partial,
  };
}

let nextId = 1;
function kept(key: string, partial: Partial<KeptMusicTrack> = {}, shown: Partial<MusicTrack> = {}): KeptMusicTrack {
  return {
    fileId: nextId++, itemId: key, trackKey: key, origin: key.startsWith("jf:") ? "library" : "external", variant: "original", preset: null,
    status: "complete", errorCode: null, pausedByUser: false, bytesDone: 1, expectedSize: 1, title: key, artist: null, album: null, albumKey: null,
    discNumber: null, trackNumber: null, durationMs: 1000, coverRel: null, sourcePath: null, trackJson: JSON.stringify(track(key, shown)), createdAt: 0,
    ...partial,
  };
}

const collection = (key: string, kind: KeptMusicCollection["kind"], trackKeys: string[]): KeptMusicCollection => ({
  key, kind, title: key, subtitle: null, coverItemId: null, trackKeys, updatedAt: 0,
});

const inputs = (partial: Partial<SyncInputs>): SyncInputs => ({ kept: [], collections: [], playlists: new Map(), twins: new Map(), wanted: new Map(), canKeep: () => true, ...partial });
const saved = (out: ReturnType<typeof planSync>) => out.saveCollections.map((c) => [c.key, c.trackKeys]);

const PL = "playlist:jf:p1";
const EXT = "ext:musique:ytm:t:x";
const relue = new Map([[PL, [track("jf:a"), track("jf:z"), track("jf:b")]]]);
const twins = new Map([[EXT, track("jf:z")]]);

describe("playlist ordinaire gardée entière", () => {
  it("version Jellyfin pas encore sur l'appareil : la copie d'ailleurs reste à sa place, rien ne part", () => {
    const out = planSync(inputs({ kept: [kept("jf:a"), kept(EXT), kept("jf:b")], collections: [collection(PL, "playlist", ["jf:a", EXT, "jf:b"])], playlists: relue, twins }));
    expect(out.keep.map((t) => t.key)).toEqual(["jf:z"]);
    expect(out.removeFileIds).toEqual([]);
    expect(saved(out)).toEqual([]);
  });

  it("version Jellyfin en cours de transfert : toujours la copie d'ailleurs", () => {
    const out = planSync(inputs({ kept: [kept("jf:a"), kept(EXT), kept("jf:z", { status: "downloading" }), kept("jf:b")], collections: [collection(PL, "playlist", ["jf:a", EXT, "jf:b"])], playlists: relue, twins }));
    expect(out).toEqual({ keep: [], removeFileIds: [], saveCollections: [], removeCollections: [] });
  });

  it("version Jellyfin complète : elle prend la place de la copie d'ailleurs, qui part", () => {
    const old = kept(EXT);
    const out = planSync(inputs({ kept: [kept("jf:a"), old, kept("jf:z"), kept("jf:b")], collections: [collection(PL, "playlist", ["jf:a", EXT, "jf:b"])], playlists: relue, twins }));
    expect(out.removeFileIds).toEqual([old.fileId]);
    expect(saved(out)).toEqual([[PL, ["jf:a", "jf:z", "jf:b"]]]);
  });

  it("le titre vraiment retiré de la playlist part toujours", () => {
    const old = kept(EXT);
    const out = planSync(inputs({ kept: [kept("jf:a"), old], collections: [collection(PL, "playlist", ["jf:a", EXT])], playlists: new Map([[PL, [track("jf:a")]]]), twins }));
    expect(out.removeFileIds).toEqual([old.fileId]);
  });
});

describe("playlist IMPORTÉE gardée entière (l'entrée change d'identité chez l'extension, puis entre dans Jellyfin)", () => {
  const IMP = "ext:musique:imp:r";
  const chain = new Map([[IMP, track(EXT)], [EXT, track("jf:z")]]);

  it("gardée sous sa fiche d'hier, la version Jellyfin pas encore là : la copie reste à sa place", () => {
    const out = planSync(inputs({ kept: [kept("jf:a"), kept(IMP), kept("jf:b")], collections: [collection(PL, "playlist", ["jf:a", IMP, "jf:b"])], playlists: relue, twins: chain }));
    expect(out.keep.map((t) => t.key)).toEqual(["jf:z"]);
    expect(out.removeFileIds).toEqual([]);
    expect(saved(out)).toEqual([]);
  });

  it("la version Jellyfin complète : elle prend la place", () => {
    const old = kept(IMP);
    const out = planSync(inputs({ kept: [kept("jf:a"), old, kept("jf:z"), kept("jf:b")], collections: [collection(PL, "playlist", ["jf:a", IMP, "jf:b"])], playlists: relue, twins: chain }));
    expect(out.removeFileIds).toEqual([old.fileId]);
    expect(saved(out)).toEqual([[PL, ["jf:a", "jf:z", "jf:b"]]]);
  });
});

describe("titre gardé SEUL (la playlist ne l'est pas)", () => {
  it("la retenue garde la copie d'ailleurs jusqu'à la version Jellyfin complète, puis passe à elle", () => {
    const old = kept(EXT);
    const hold = collection(holdKey(EXT), "track", [EXT]);
    const first = planSync(inputs({ kept: [old], collections: [hold], twins }));
    expect(first).toEqual({ keep: [track("jf:z")], removeFileIds: [], saveCollections: [], removeCollections: [] });
    const done = planSync(inputs({ kept: [old, kept("jf:z")], collections: [hold], twins }));
    expect(done.removeFileIds).toEqual([old.fileId]);
    expect(saved(done)).toEqual([[holdKey("jf:z"), ["jf:z"]]]);
    expect(done.removeCollections).toEqual([holdKey(EXT)]);
  });
});

describe("twinsInPlaylists — la version Jellyfin lue dans la playlist relue (`music:resolved` manqué)", () => {
  const ext = kept(EXT, {}, SONG);
  const library = track("jf:z", SONG);
  const held = [collection(PL, "playlist", ["jf:a", EXT])];

  it("la playlist ne cite plus le titre d'ailleurs mais le même morceau de la bibliothèque : c'est son jumeau", () => {
    expect([...twinsInPlaylists([ext], held, new Map([[PL, [track("jf:a"), library]]]))]).toEqual([[EXT, library]]);
  });

  it("encore cité, un autre morceau, ou deux candidats : aucun jumeau", () => {
    expect(twinsInPlaylists([ext], held, new Map([[PL, [track(EXT, SONG), library]]])).size).toBe(0);
    expect(twinsInPlaylists([ext], held, new Map([[PL, [track("jf:a"), track("jf:y")]]])).size).toBe(0);
    expect(twinsInPlaylists([ext], held, new Map([[PL, [library, track("jf:w", SONG)]]])).size).toBe(0);
  });

  it("sans jumeau appris, le plan effaçait la copie aussitôt ; avec lui, elle reste", () => {
    const now = new Map([[PL, [track("jf:a"), library]]]);
    const input = inputs({ kept: [kept("jf:a"), ext], collections: held, playlists: now });
    expect(planSync(input).removeFileIds).toEqual([ext.fileId]);
    const learned = planSync({ ...input, twins: twinsInPlaylists(input.kept, held, now) });
    expect(learned.removeFileIds).toEqual([]);
    expect(learned.keep.map((t) => t.key)).toEqual(["jf:z"]);
    expect(saved(learned)).toEqual([]);
  });
});
