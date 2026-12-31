import { describe, expect, it } from "vitest";
import type { MusicAlbum, MusicTrack } from "@tentacle-tv/shared/music";
import { albumPreview, rememberAlbumPreview } from "../env/albumPreviews";
import { albumRows } from "./albumRows";

const track = (key: string) => ({ key }) as MusicTrack;
const says = (rows: ReturnType<typeof albumRows>) => rows.map((row) => (row.kind === "disc" ? `disque ${row.disc}` : `${row.index} ${row.track.key}`));

describe("la page d'un album", () => {
  it("chaque disque s'annonce avant son premier titre ; un seul, aucun", () => {
    const tracks = [track("a"), track("b"), track("c")];
    expect(says(albumRows({ tracks, discs: [{ disc: 1, at: 0 }, { disc: 2, at: 2 }] }))).toEqual(["disque 1", "0 a", "1 b", "disque 2", "2 c"]);
    expect(says(albumRows({ tracks, discs: [] }))).toEqual(["0 a", "1 b", "2 c"]);
  });

  it("montre d'abord ce que la carte montrait, sans ses titres ; les plus anciennes cartes s'oublient", () => {
    const album = (title: string) => ({ title, label: "L", tracks: [track("a")] }) as unknown as MusicAlbum;
    rememberAlbumPreview("ext:x:0", album("premier"));
    expect(albumPreview("ext:x:0")).toMatchObject({ title: "premier", tracks: undefined, label: undefined });
    for (let at = 1; at <= 200; at++) rememberAlbumPreview(`ext:x:${at}`, album(String(at)));
    expect(albumPreview("ext:x:0")).toBeUndefined();
    expect(albumPreview("ext:x:200")?.title).toBe("200");
  });
});
