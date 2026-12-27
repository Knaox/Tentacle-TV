import { describe, expect, it } from "vitest";
import type { PlayerSubtitleFile } from "@tentacle-tv/core/generated/PlayerSubtitleFile";
import type { MpvTrack } from "../../../modules/mpv-player";
import { subtitleMove, tracksOf } from "./mpvTracks";

const track = (change: Partial<MpvTrack>): MpvTrack => ({ id: 1, type: "audio", external: false, selected: false, default: false, forced: false, ...change });
const file = (key: string, url: string): PlayerSubtitleFile => ({ key, url, codec: "srt", language: "fra", label: "", forced: false });

const FILES = [file("3", "https://jf.test/Subtitles/3/Stream.srt?ApiKey=x"), file("local-0", "/garde/Le film é/3.srt")];
const LIST = [
  track({ id: 1, type: "video", width: 1920 }),
  track({ id: 1, selected: true, lang: "fra" }),
  track({ id: 2, lang: "eng" }),
  track({ id: 1, type: "sub", lang: "eng" }),
  track({ id: 2, type: "sub", external: true, externalFilename: "file:///garde/Le%20film%20%C3%A9/3.srt", selected: true }),
];

describe("les pistes de mpv dans les mots du moteur", () => {
  it("range chaque sorte, et reconnaît un fichier ajouté à son adresse", () => {
    const told = tracksOf(LIST, FILES, 1920);
    expect(told.audio.map(({ id }) => id)).toEqual(["1", "2"]);
    expect(told.subtitles.map(({ id, file: key }) => [id, key])).toEqual([["1", null], ["2", "local-0"]]);
    expect(told).toMatchObject({ audioOn: "1", subtitleOn: { kind: "file", key: "local-0" }, width: 1920 });
  });

  it("n'ajoute un fichier qu'une fois", () => {
    expect(subtitleMove({ kind: "file", key: "local-0" }, LIST, FILES)).toEqual({ kind: "show", id: 2 });
    expect(subtitleMove({ kind: "file", key: "3" }, LIST, FILES)).toEqual({ kind: "add", url: FILES[0].url });
    expect(subtitleMove({ kind: "track", id: "1" }, LIST, FILES)).toEqual({ kind: "show", id: 1 });
    expect(subtitleMove({ kind: "off" }, LIST, FILES)).toEqual({ kind: "off" });
    expect(subtitleMove({ kind: "file", key: "inconnu" }, LIST, FILES)).toEqual({ kind: "none" });
  });
});
