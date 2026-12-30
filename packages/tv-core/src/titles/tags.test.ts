import type { MediaStream } from "@tentacle-tv/shared";
import { describe, expect, it } from "vitest";
import { tvClock, tvTags } from "./tags";

type Track = Partial<MediaStream> & { Type: string };
const item = (...tracks: Track[]) => ({ MediaSources: [{ Id: "s", Container: "mkv", MediaStreams: tracks }] }) as unknown as Parameters<typeof tvTags>[0];
const video = (width: number, range = "SDR"): Track => ({ Type: "Video", Width: width, Height: Math.round((width * 9) / 16), VideoRangeType: range });
const audio = (Language?: string, Profile?: string): Track => ({ Type: "Audio", Language, Profile });
const subtitle = (Language: string): Track => ({ Type: "Subtitle", Language });

describe("les étiquettes d'un titre", () => {
  it("l'image, le son, puis les langues ; trois au plus", () => {
    expect(tvTags(item(video(3840, "HDR10"), audio("eng", "Dolby Digital Plus + Dolby Atmos"), subtitle("fre")), "fr")).toEqual(["4K", "HDR", "Atmos"]);
    expect(tvTags(item(video(3840), audio("eng"), subtitle("fre")), "fr")).toEqual(["4K", "VO · ST FR"]);
    expect(tvTags(item(video(3840, "DOVIWithHDR10"), audio("fre")), "fr")).toEqual(["4K", "Dolby Vision", "VF"]);
  });

  it("une image nette sans être 4K dit HD ; en dessous, rien", () => {
    expect(tvTags(item(video(1920), audio("fre"), audio("eng"), subtitle("fre")), "fr")).toEqual(["HD", "VF · VOSTFR"]);
    expect(tvTags(item(video(720), audio("fre")), "fr")).toEqual(["VF"]);
  });

  it("les mots du salon, en français", () => {
    const spoken = (...tracks: Track[]) => tvTags(item(video(720), ...tracks), "fr-FR")[0];
    expect(spoken(audio("fra"), audio("jpn"))).toBe("VF · VO");
    expect(spoken(audio("jpn"))).toBeUndefined();
    expect(spoken(audio("zxx"))).toBe("Sans dialogue");
    expect(spoken()).toBe("Sans dialogue");
    expect(spoken(audio(undefined))).toBeUndefined();
  });

  it("ailleurs, les codes de langue", () => {
    const spoken = (...tracks: Track[]) => tvTags(item(video(720), ...tracks), "en")[0];
    expect(spoken(audio("eng"), audio("jpn"))).toBe("EN · JA");
    expect(spoken(audio("jpn"), subtitle("eng"))).toBe("JA · SUB EN");
    expect(spoken(audio("jpn"))).toBe("JA");
  });

  it("sans flux (une série, une liste légère), aucune étiquette", () => {
    expect(tvTags({} as Parameters<typeof tvTags>[0], "fr")).toEqual([]);
    expect(tvTags(null, "fr")).toEqual([]);
  });
});

describe("l'horloge d'un temps", () => {
  it("« 3:18 », « 1:02:09 »", () => {
    expect(tvClock(198 * 10_000_000)).toBe("3:18");
    expect(tvClock(3729 * 10_000_000)).toBe("1:02:09");
    expect(tvClock(-5)).toBe("0:00");
  });
});
