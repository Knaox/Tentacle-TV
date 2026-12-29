import { describe, expect, it, vi } from "vitest";
import type { OfflineKeepSheet } from "@tentacle-tv/core/generated/OfflineKeepSheet";
import type { OfflineKeepHint } from "@tentacle-tv/core/generated/OfflineKeepHint";
import type { OfflineKeepTitle } from "@tentacle-tv/core/generated/OfflineKeepTitle";

vi.mock("@tentacle-tv/shared", () => ({ i18n: { t: (key: string) => key.split(":")[1] } }));
vi.mock("@tentacle-tv/api-client", () => ({ useCoreQuery: () => undefined }));
vi.mock("../engine/askOffline", () => ({ askOffline: () => undefined }));
vi.mock("../engine/deviceFiles", () => ({ freeBytes: () => 0 }));
vi.mock("./keepDevice", () => ({ KEEP_DEVICE: { system: "ios", av1: true } }));
vi.mock("../device/DeleteAfter", () => ({}));

const { hintsOf, versionNote } = await import("./keepWords");
const { weightOf } = await import("./useKeepSheet");
const t = (key: string, params: Record<string, unknown> = {}): string => `${key.split(":")[1]}${Object.keys(params).length > 0 ? `(${Object.values(params).join("|")})` : ""}`;

const title = (itemId: string, season: number | null, taken = false): OfflineKeepTitle => ({ itemId, name: itemId, season, seasonName: null, episode: 1, taken });
const phrase = (key: string, params: OfflineKeepHint["phrase"]["params"] = {}) => ({ key: `offline:${key}`, params });
const sheet: OfflineKeepSheet = {
  name: "Zone", scope: "series", scopes: [], titles: [title("a", 0), title("b", 1, true), title("c", 1), title("d", 2)],
  seasons: [],
  versions: [{ id: "original", name: phrase("sheetOriginal"), picture: "4K", sizes: [10, 20, 30, null] }, { id: "p720", name: phrase("versionLight", { height: "720" }), picture: "720p", sizes: [1, 2, 3, 4] }],
  audio: [{ id: "fra", label: "Français" }], imageSubtitles: [{ id: "5", label: "PGS" }],
  notes: { unplayableAudio: ["DTS"], lightOnly: false, lightAudio: "Anglais", dolbyVision: false },
  hints: [
    { light: false, when: "always", phrase: phrase("audioUnplayableWarning", { track: "DTS" }) },
    { light: true, when: "audio", phrase: phrase("audioKeptHint", { track: "Anglais" }) },
    { light: true, when: "unburnt", phrase: phrase("imageSubsHint") },
  ],
};

describe("la feuille « garder »", () => {
  it("ne pèse que ce qui partira : ni ce qui est déjà là, ni ce qu'on a écarté", () => {
    expect(weightOf(sheet, "original", new Set())).toBe(40);
    expect(weightOf(sheet, "p720", new Set(["a"]))).toBe(7);
    expect(weightOf(sheet, "original", new Set(["a", "c"]))).toBeNull();
  });

  it("dit ce que pèse une version", () => {
    expect(versionNote(sheet.versions[0]!, null, t)).toBe("4K, sizeUnknown");
  });

  it("prévient de ce que CHAQUE version perd, avec la piste choisie", () => {
    expect(hintsOf(sheet, "original", null, false, t)).toEqual(["audioUnplayableWarning(DTS)"]);
    expect(hintsOf(sheet, "p720", null, false, t)).toEqual(["audioKeptHint(Anglais)", "imageSubsHint"]);
    expect(hintsOf(sheet, "p720", "fra", true, t)).toEqual(["audioKeptHint(Français)"]);
  });
});
