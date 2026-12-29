import { describe, expect, it, vi } from "vitest";
import en from "../../../../../packages/shared/src/i18n/locales/en/offline";
import fr from "../../../../../packages/shared/src/i18n/locales/fr/offline";

const h = vi.hoisted(() => ({ language: "fr", told: [] as unknown[] }));

vi.mock("@tentacle-tv/shared", () => ({
  i18n: {
    get language() { return h.language; },
    get resolvedLanguage() { return h.language; },
    getResource: (language: string, _space: string, key: string) => ({ fr, en })[language as "fr" | "en"][key as keyof typeof fr],
    on: () => undefined,
  },
}));
vi.mock("../deviceSettings", () => ({ isLiveTransfers: () => true, isNotifyReady: () => false, subscribeDeviceSettings: () => () => undefined }));
vi.mock("../engine/askOffline", () => ({ askOfflineNow: async (intent: unknown) => void h.told.push(intent) }));

const { followSetup } = await import("./followSetup");

const phrases = (value: unknown): string[] => (typeof value === "string" ? [value] : Object.values(value as object).flatMap(phrases));
const places = (text: string): string[] => [...text.matchAll(/\{\{(\w+)\}\}/g)].map(([, name]) => name!).sort();

describe("les mots donnés au moteur pour suivre un lot", () => {
  it.each(["fr", "en"])("%s : aucun ne manque, et chacun garde ses places", (language) => {
    h.language = language;
    const { words, ...rest } = followSetup();
    expect(rest).toEqual({ lang: language, live: true, notifyReady: false });
    expect(phrases(words).every((text) => text.length > 0)).toBe(true);
    expect(places(words.titles.other)).toEqual(["count"]);
    expect(places(words.series.one)).toEqual(["count", "series"]);
    expect(places(words.readyInTime)).toEqual(["time"]);
    expect(places(words.preparing.other)).toEqual(["count"]);
    expect(places(words.ready.one)).toEqual(["title"]);
    expect(places(words.readySeries)).toEqual(["count", "series"]);
    expect(places(words.diskFull)).toEqual(["title"]);
  });

  it("jamais le mot que les relecteurs d'Apple refusent", () => {
    for (const language of ["fr", "en"]) {
      h.language = language;
      expect(phrases(followSetup().words).join(" ")).not.toMatch(/télécharg|download/i);
    }
  });
});
