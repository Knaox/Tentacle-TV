/**
 * Damien, 10/12 (bureau 1.50.0, mobile 1.40.0) : « dès que le titre est dans la bibliothèque Jellyfin, il DISPARAÎT de
 * la playlist ». La playlist EN LIGNE, à chaque étape de l'arrivée d'un titre ajouté par l'extension (attente ouverte,
 * entrée posée, attente close ou encore listée, ordre personnalisé) : le titre est montré une fois, à sa place.
 */

import { describe, expect, it } from "vitest";
import type { MusicPlaylistEntry, PendingMusicItem } from "../music";
import { applyCustomOrder } from "../music";
import { externalTrack, libraryTrack } from "./fixtures";
import { libraryFirst } from "./libraryFirst";
import { customOf, rowSubject } from "./lists/listView";
import { mergePlaylist } from "./pendingMerge";

const PL = "pl";
const song = { title: "Aube", artists: [{ name: "Nova", mbid: null, jellyfinId: null }], durationMs: 200_000 };
const asked = externalTrack("sillon", "ytm:t:x", song);
const arrived = libraryTrack("z", { ...song, artists: [{ name: "Nova", mbid: null, jellyfinId: "artist-n" }] });
const entry = (id: string, position: number, track = libraryTrack(id)): MusicPlaylistEntry => ({ entryId: `e-${id}`, position, track });
const waiting = (overrides: Partial<PendingMusicItem> = {}): PendingMusicItem => ({
  operationId: "op-x", externalId: "ytm:t:x", kind: "playlistAdd", playlistId: PL, position: 1, track: asked, state: "pending", createdAt: 1, ...overrides,
});

const shown = (entries: MusicPlaylistEntry[], pending: PendingMusicItem[], owned = new Map()) =>
  libraryFirst(mergePlaylist(entries, pending, PL), owned).map((r) => [r.rowKey, r.track.key]);

describe("une playlist en ligne, le titre ajouté par l'extension qui entre dans Jellyfin", () => {
  it("en attente : à sa place", () => {
    expect(shown([entry("a", 0), entry("b", 1)], [waiting()])).toEqual([["e-a", "jf:a"], ["pending:op-x", asked.key], ["e-b", "jf:b"]]);
  });

  it("posé dans Jellyfin, l'attente close : l'entrée, à la même place", () => {
    expect(shown([entry("a", 0), entry("z", 1, arrived), entry("b", 2)], [])).toEqual([["e-a", "jf:a"], ["e-z", "jf:z"], ["e-b", "jf:b"]]);
  });

  it("posé, l'attente encore listée (même enregistrement) : une seule rangée, l'entrée", () => {
    const rec = "5b11f4ce-a62d-471e-81fc-a69a8278c7da";
    const mbids = { recording: rec, release: null, releaseGroup: null, artists: [] };
    const rows = shown([entry("a", 0), entry("z", 1, { ...arrived, mbids }), entry("b", 2)], [waiting({ track: { ...asked, mbids } })]);
    expect(rows).toEqual([["e-a", "jf:a"], ["e-z", "jf:z"], ["e-b", "jf:b"]]);
  });

  it("posé, l'attente encore listée sans MBID : la bibliothèque la reconnaît, une seule rangée — l'entrée", () => {
    const rows = shown([entry("a", 0), entry("z", 1, arrived), entry("b", 2)], [waiting()], new Map([[asked.key, arrived]]));
    expect(rows).toEqual([["e-a", "jf:a"], ["e-z", "jf:z"], ["e-b", "jf:b"]]);
  });

  it("pas encore posé mais déjà dans la bibliothèque : l'attente se montre comme le titre de la bibliothèque", () => {
    const rows = shown([entry("a", 0), entry("b", 1)], [waiting()], new Map([[asked.key, arrived]]));
    expect(rows).toEqual([["e-a", "jf:a"], ["pending:op-x", "jf:z"], ["e-b", "jf:b"]]);
  });

  it("ordre personnalisé : l'entrée posée en tête par Jellyfin reprend la place de son attente", () => {
    const before = mergePlaylist([entry("a", 0), entry("b", 1)], [waiting({ position: 2 })], PL);
    const custom = customOf(before);
    const after = mergePlaylist([entry("z", 0, arrived), entry("a", 1), entry("b", 2)], [], PL);
    const ordered = applyCustomOrder(after, (r) => rowSubject(r, null), custom);
    expect(ordered.map((r) => r.track.key)).toEqual(["jf:a", "jf:b", "jf:z"]);
  });
});
