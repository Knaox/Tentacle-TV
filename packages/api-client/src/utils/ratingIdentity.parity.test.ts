/**
 * Parité de l'identité de notation avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/detail/ratings.rs`) : intention
 * `library.ratingIdentities`.
 */
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { describe } from "vitest";
import type { MediaItem } from "@tentacle-tv/shared";
import { ratingKey } from "../hooks/useRatings";
import { episodeRatingIdentityFor, ratingIdentityForItem, tmdbIdForItem } from "./ratingIdentity";


const it = (id: string, type: string, tmdb?: string, extra: Partial<MediaItem> = {}): MediaItem =>
  ({ Id: id, Name: id, Type: type, ...(tmdb === undefined ? {} : { ProviderIds: { Tmdb: tmdb, Imdb: "tt1" } }), ...extra }) as MediaItem;
const ITEMS: MediaItem[] = [
  it("m1", "Movie", "603"), it("m2", "Movie"), it("m3", "Movie", ""), it("m4", "Movie", "0"), it("m5", "Movie", "-4"), it("m6", "Movie", "603abc"),
  it("m7", "Movie", " 42 "), it("m8", "Movie", "1e3"), it("m9", "Movie", "12.5"), it("m10", "Movie", "Infinity"), it("m11", "Movie", "  "),
  it("s1", "Series", "1399"), it("b1", "BoxSet", "10"),
  it("e1", "Episode", undefined, { ParentIndexNumber: 2, IndexNumber: 5 }), it("e2", "Episode", "777", { ParentIndexNumber: 0, IndexNumber: 0 }),
  it("e3", "Episode", undefined, { ParentIndexNumber: 2 }), it("e4", "Episode", undefined, { IndexNumber: 5 }), it("sa", "Season", undefined, { ParentIndexNumber: 2, IndexNumber: 5 }),
];

describe("identité de notation — parité", () => {
  parityCases(
    "library/rating-identities.cases.json",
    ([1399, null, 0] as Array<number | null>).map((seriesTmdbId): ParityInput<{ items: MediaItem[]; seriesTmdbId: number | null }> => ({
      name: `série TMDB ${String(seriesTmdbId)}`, input: { items: ITEMS, seriesTmdbId },
    })),
    ({ items, seriesTmdbId }) => items.map((item) => {
      const identity = ratingIdentityForItem(item);
      const episodeIdentity = episodeRatingIdentityFor(item, seriesTmdbId);
      const keyed = identity ?? episodeIdentity;
      return { tmdbId: tmdbIdForItem(item), identity, episodeIdentity, key: keyed ? ratingKey(keyed) : null };
    }),
  );
});
