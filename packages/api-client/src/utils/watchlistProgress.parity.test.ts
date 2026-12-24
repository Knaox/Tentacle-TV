/**
 * Parité de l'avancement de Ma liste avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/account/watchlist.rs`) : intentions
 * `library.watchlistProgress`, `watchlistStage`, `watchlistResumeQueue`.
 */
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { describe } from "vitest";
import type { MediaItem, UserItemData } from "@tentacle-tv/shared";
import {
  filterByWatchStage, parseWatchStageFilter, resumeQueue, summarizeWatchlist, watchProgress, watchRemaining, watchStage,
} from "./watchlistProgress";


const MIN = 600_000_000;
const it = (id: string, type: string, user?: Partial<UserItemData>, extra: Partial<MediaItem> = {}): MediaItem =>
  ({ Id: id, Name: id, Type: type, ...(user ? { UserData: { PlaybackPositionTicks: 0, PlayCount: 0, IsFavorite: false, Played: false, ...user } } : {}), ...extra }) as MediaItem;
const ITEMS: MediaItem[] = [
  it("m0", "Movie"), it("m1", "Movie", {}), it("m2", "Movie", { Played: true, PlayedPercentage: 40 }),
  it("m3", "Movie", { PlaybackPositionTicks: 30 * MIN, PlayedPercentage: 25, LastPlayedDate: "2026-10-02T20:00:00.0000000Z" }, { RunTimeTicks: 120 * MIN }),
  it("m4", "Movie", { PlayedPercentage: 99.5, LastPlayedDate: "2026-10-05T08:00:00.0000000Z" }, { RunTimeTicks: 120 * MIN }),
  it("m5", "Movie", { PlayedPercentage: 100 }), it("m6", "Movie", { PlayedPercentage: 150 }), it("m7", "Movie", { PlayedPercentage: -3 }),
  it("m8", "Movie", { PlaybackPositionTicks: 119.8 * MIN }, { RunTimeTicks: 120 * MIN }),
  it("m9", "Movie", { PlaybackPositionTicks: 121 * MIN, LastPlayedDate: "jamais" }, { RunTimeTicks: 120 * MIN }),
  it("m10", "Movie", { PlaybackPositionTicks: 10 * MIN, LastPlayedDate: "2026-10-05T08:00:00.0000000Z" }),
  it("m11", "Movie", { PlaybackPositionTicks: 44.5 * MIN }, { RunTimeTicks: 90 * MIN }),
  it("s0", "Series", {}), it("s1", "Series", { PlayCount: 3, UnplayedItemCount: 7, PlayedPercentage: 30, LastPlayedDate: "2026-10-03T20:00:00.0000000Z" }),
  it("s2", "Series", { PlayCount: 3, UnplayedItemCount: 0 }), it("s3", "Series", { PlayCount: 1 }), it("s4", "Series", { Played: true, PlayCount: 12 }),
  it("s5", "Series", { PlaybackPositionTicks: 5, PlayedPercentage: 12 }),
];

describe("avancement de Ma liste — parité", () => {
  parityCases("library/watchlist-progress.cases.json", [
    { name: "liste vide", input: { items: [] as MediaItem[] } },
    { name: "films et séries à toutes les étapes", input: { items: ITEMS } },
  ], ({ items }) => ({
    items: items.map((item) => ({ stage: watchStage(item), progress: watchProgress(item), remaining: watchRemaining(item) })),
    summary: summarizeWatchlist(items),
  }));
  parityCases(
    "library/watchlist-stage.cases.json",
    (["all", "new", "inProgress", "watched", "inprogress", "", null, undefined] as Array<string | null | undefined>)
      .map((stage): ParityInput<{ items: MediaItem[]; stage: string | null | undefined }> => ({ name: `étape ${String(stage)}`, input: { items: ITEMS, stage } })),
    ({ items, stage }) => {
      const filter = parseWatchStageFilter(stage);
      return { filter, items: filterByWatchStage(items, filter) };
    },
  );
  parityCases(
    "library/watchlist-resume-queue.cases.json",
    ([undefined, 3, 0] as Array<number | undefined>).map((limit): ParityInput<{ items: MediaItem[]; limit?: number }> => ({ name: `limite ${String(limit)}`, input: { items: ITEMS, limit } })),
    ({ items, limit }) => resumeQueue(items, limit),
  );
});
