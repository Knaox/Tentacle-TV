import { beforeEach, describe, expect, it, vi } from "vitest";
import type { MusicAlbum, MusicTrack } from "@tentacle-tv/shared/music";

const { kept } = vi.hoisted(() => ({ kept: new Set<string>() }));
vi.mock("@tentacle-tv/api-client", () => ({ askCore: vi.fn(), onCoreDoorReady: vi.fn(), whenCoreDoorSettled: async () => null, useCoreQuery: vi.fn() }));
vi.mock("../../offline/keptMusic", () => ({ keptMusicStore: { completeTrack: (key: string) => (kept.has(key) ? {} : null) }, subscribeKeptMusic: () => () => undefined }));

import { ownershipOf } from "./owned";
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

describe("ce que la bibliothèque a déjà", () => {
  it("la pastille d'un album, telle que le moteur l'a posée", () => {
    expect(ownershipOf(album("ext:x:q"))).toBeNull();
    expect(ownershipOf(album("ext:x:q", { ownership: "partial" }))).toBe("partial");
  });
});
