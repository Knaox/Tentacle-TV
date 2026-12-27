import { beforeEach, describe, expect, it, vi } from "vitest";
import type { PageSnapshot } from "./pageSnapshot";
import type { RecoState } from "./serveContext";

const pokePage = vi.fn();
const OLD_POOL = new Date("2026-09-01T09:00:00.000Z");
let state: RecoState = "disabled";
let stored: PageSnapshot;

vi.mock("./generationJob", () => ({
  isPoolGenerating: () => false,
  // Un vivier d'avant reste en base, quel que soit l'état d'aujourd'hui.
  poolStatus: async () => ({ stamp: { generatedAt: OLD_POOL }, generating: false, stale: true }),
}));
vi.mock("./pageJobs", () => ({ pokePage: (...args: unknown[]) => pokePage(...args), buildSnapshotOnce: async () => stored }));
vi.mock("./pageSnapshot", () => ({ readGlobalsStamp: async () => null, readSnapshot: async () => stored, touchSnapshot: () => undefined }));
vi.mock("./impressions", () => ({ noteServedRows: () => undefined }));
vi.mock("./profileBuilder", () => ({ isRebuilding: () => false }));
vi.mock("./recoRights", () => ({ rightsFilterFor: async () => () => true }));
vi.mock("./trendingHead", () => ({ trendingHeadItems: async () => [], withTrendingHead: (rows: unknown) => rows }));
vi.mock("./pageBuilder", () => ({ PAGE_ROW_MIN_ITEMS: 6 }));
vi.mock("./serveContext", () => ({
  serveContext: async () => ({
    state, signalCount: 0, bootstrapping: false, exclude: new Set(), includeVigie: true, tmdbConfigured: false,
    personalized: false, profileComputedAt: null, settingsUpdatedAt: null,
  }),
}));

import { servePage } from "./pageService";
import { pagePoolDate, utcDayKey } from "./pageRows";

/** La page telle que le constructeur la rend, à l'instant, pour l'état du moment. */
function justBuilt(): PageSnapshot {
  const now = new Date();
  return {
    version: 1, builtAt: now.toISOString(), dayKey: utcDayKey(now), state, poolGeneratedAt: pagePoolDate(state, OLD_POOL),
    poolPreliminary: false, profileComputedAt: null, settingsUpdatedAt: null, globalsGeneratedAt: null, filter: null, rows: [],
  };
}

describe("servePage", () => {
  beforeEach(() => pokePage.mockClear());

  it.each(["disabled", "cold"] as const)("« %s » avec un vieux vivier en base : une page à jour ne se reconstruit pas", async (now) => {
    state = now;
    stored = justBuilt();
    expect(stored.poolGeneratedAt).toBeNull();
    await servePage("compte", null);
    await servePage("compte", null);
    expect(pokePage).not.toHaveBeenCalled();
  });

  it("« ready » : un pool plus neuf que la page la fait bien reconstruire", async () => {
    state = "ready";
    stored = { ...justBuilt(), poolGeneratedAt: "2026-08-31T09:00:00.000Z" };
    await servePage("compte", null);
    expect(pokePage).toHaveBeenCalledWith("compte", "pool");
  });
});
