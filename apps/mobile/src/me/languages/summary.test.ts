import { describe, expect, it } from "vitest";
import type { Said } from "@tentacle-tv/core/generated/Said";
import { summarize } from "./summary";

const one = (code: string, key: string) => ({ code, label: { key } });
const choices = {
  audio: [one("", "default"), one("original", "langOriginal"), one("jpn", "langJa"), one("eng", "langEn")],
  subtitles: [one("", "none"), one("fre", "langFr")],
  modes: [one("none", "modeDisabled"), one("always", "modeAlwaysOn")],
};
const say = (said: Said) => (typeof said === "string" ? said : said.key);
const of = (audioLang: string | null, subtitleLang: string | null, subtitleMode: string) => summarize({ audioLang, subtitleLang, subtitleMode }, choices, say, { audio: "audio", subtitles: "subtitles" });

describe("résumé des langues d'une bibliothèque", () => {
  it("rien de choisi : pas de résumé", () => {
    expect(summarize(null, choices, say, { audio: "a", subtitles: "s" })).toBeNull();
    expect(of(null, null, "none")).toBeNull();
  });

  it("audio et sous-titres, avec leur mode ; « VO » se nomme comme telle", () => {
    expect(of("jpn", "fre", "always")).toBe("audio : langJa, subtitles : langFr (modeAlwaysOn)");
    expect(of("original", null, "none")).toBe("audio : langOriginal");
  });

  it("des sous-titres désactivés ne s'annoncent pas", () => {
    expect(of("eng", "fre", "none")).toBe("audio : langEn");
  });
});
