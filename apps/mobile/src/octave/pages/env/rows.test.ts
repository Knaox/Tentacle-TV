import { beforeEach, describe, expect, it, vi } from "vitest";
import type { MusicAlbum, MusicTrack } from "@tentacle-tv/shared/music";

const { kept } = vi.hoisted(() => ({ kept: new Set<string>() }));
vi.mock("@tentacle-tv/api-client", () => ({ askCore: vi.fn(), onCoreDoorReady: vi.fn(), whenCoreDoorSettled: async () => null, useCoreQuery: vi.fn() }));
vi.mock("../../offline/keptMusic", () => ({ keptMusicStore: { completeTrack: (key: string) => (kept.has(key) ? {} : null) }, subscribeKeptMusic: () => () => undefined }));

import { ownedCount, ownedLists, ownershipOf, searchAlbumOwnership } from "./owned";
import { isRowGreyed, learnRows, playabilityOf, unknownKeys } from "./rowPlayability";

const track = (key: string, fields: object = {}) => ({ key, jellyfinId: key.startsWith("jf:") ? key.slice(3) : null, external: null, title: key, artists: [], availability: "remote", favorite: false, ...fields }) as unknown as MusicTrack;
const album = (key: string, fields: object = {}) => ({ key, jellyfinId: key.startsWith("jf:") ? key.slice(3) : null, title: key, artists: [], ...fields }) as unknown as MusicAlbum;
const refused = { state: "unplayable", reason: "region", greyed: true };

describe("un titre se lit-il ?", () => {
  beforeEach(() => kept.clear());

  it("le moteur le dit dans la rangée : rien à dire, il se lit", () => {
    expect(playabilityOf(track("ext:x:1", { playability: null, playable: "no" })).greyed).toBe(false);
    expect(isRowGreyed(track("ext:x:1", { playability: refused }))).toBe(true);
    expect(playabilityOf(null).state).toBe("playable");
  });

  it("ce qu'il apprend ensuite prend le pas, sur toutes les listes", () => {
    const row = track("ext:x:2", { playability: { state: "unknown", reason: null, greyed: false } });
    expect(unknownKeys([row, track("jf:1", { playability: null })])).toEqual(["ext:x:2"]);
    learnRows([{ key: "ext:x:2", playability: refused as never }]);
    expect(isRowGreyed(row)).toBe(true);
    expect(unknownKeys([row])).toEqual([]);
  });

  it("gardé sur l'appareil, ou de la bibliothèque : il se lit toujours", () => {
    kept.add("ext:x:2");
    expect(isRowGreyed(track("ext:x:2", { playability: refused }))).toBe(false);
    expect(isRowGreyed(track("jf:9", { playability: refused }))).toBe(false);
  });

  it("une rangée que le moteur n'a pas rendue dit ce qu'elle porte, et toujours le même objet", () => {
    const row = track("ext:x:3", { playable: "no", playableReason: "age" });
    expect(playabilityOf(row)).toMatchObject({ greyed: true, reason: "age" });
    expect(playabilityOf(row)).toBe(playabilityOf(row));
  });

  it("vingt titres au plus se sondent", () => {
    const many = Array.from({ length: 50 }, (_, i) => track(`ext:x:m${i}`, { playability: { state: "unknown", reason: null, greyed: false } }));
    expect(unknownKeys(many)).toHaveLength(20);
  });
});

describe("ce que la bibliothèque a déjà, dans une recherche", () => {
  const own = track("jf:a", { availability: "library" });
  const lists = {
    top: { kind: "album" as const, album: album("ext:x:al", { owned: { album: album("jf:al"), coverage: "full" } }), tracks: [track("ext:x:a", { owned: { track: own } })] },
    tracks: [track("ext:x:a", { owned: { track: own } }), track("ext:x:b")],
    albums: [album("ext:x:al", { owned: { album: album("jf:al"), coverage: "full" } }), album("ext:x:al2", { owned: { album: album("jf:al"), coverage: "full" } }), album("ext:x:p", { owned: { album: album("jf:p"), coverage: "partial" } })],
    artists: [], playlists: [],
  };

  it("chaque titre à sa place devient le sien ; un album en entier aussi, une seule fois ; en partie, il reste d'ailleurs", () => {
    const { lists: shown, albumOwnership } = ownedLists(lists as never);
    expect(shown!.tracks.map((one) => one.key)).toEqual(["jf:a", "ext:x:b"]);
    expect(shown!.albums.map((one) => one.key)).toEqual(["jf:al", "ext:x:p"]);
    expect(shown!.top).toMatchObject({ kind: "album", album: { key: "jf:al" }, tracks: [{ key: "jf:a" }] });
    expect(albumOwnership.get("jf:al")).toBe("full");
    expect(searchAlbumOwnership(shown!.albums[1]!, albumOwnership)).toBe("partial");
    expect(searchAlbumOwnership(album("jf:z"), albumOwnership)).toBe("full");
    expect(ownedCount(shown!.tracks)).toBe(1);
  });

  it("rien de reconnu : la même recherche ; pas de recherche : rien", () => {
    expect(ownedLists(null).lists).toBeNull();
    expect(ownershipOf(album("ext:x:q"))).toBeNull();
    expect(ownershipOf(album("ext:x:q", { ownership: "partial" }))).toBe("partial");
  });
});
