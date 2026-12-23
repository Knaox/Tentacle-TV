/**
 * Parité de la note et des images d'une carte avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/detail/{ratings,images}.rs`) :
 * intentions `library.cardRatings` et `library.cardImages`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaItem } from "../types/media";
import { resolveBannerImage, resolvePosterImage, type PosterImageMode } from "./cardImage";
import { cardRatingFor, missingSeriesRatingIds, type CardRatingScope } from "./cardRating";
import { resolveLogoImage } from "./logoImage";

const it = (id: string, type: MediaItem["Type"], extra: Partial<MediaItem> = {}): MediaItem => ({ Id: id, Name: id, Type: type, ...extra }) as MediaItem;

const RATED: MediaItem[] = [
  it("m1", "Movie", { CommunityRating: 7.4 }), it("m2", "Movie"), it("m3", "Movie", { CommunityRating: 0 }), it("m4", "Movie", { CommunityRating: -1 }),
  it("s1", "Series", { CommunityRating: 8.1 }), it("s2", "Series"), it("s3", "Series", { CommunityRating: 0 }),
  it("e1", "Episode", { SeriesId: "s1", CommunityRating: 6.5 }), it("e2", "Episode", { SeriesId: "s2", CommunityRating: 9 }),
  it("e3", "Episode", { SeriesId: "s9" }), it("e4", "Episode", { CommunityRating: 5 }), it("e5", "Episode", { SeriesId: "", CommunityRating: 5 }),
  it("sa1", "Season", { SeriesId: "s9" }), it("sa2", "Season", { SeriesId: "s8", CommunityRating: 4 }), it("b1", "BoxSet", { CommunityRating: 3 }),
  it("", "Series"),
];
const RATINGS: ParityInput<{ items: MediaItem[]; scope?: CardRatingScope; seriesRatings?: Record<string, number> }>[] = [
  { name: "portée par défaut, aucune note de série connue", input: { items: RATED } },
  { name: "portée série, des notes de série connues", input: { items: RATED, scope: "series", seriesRatings: { s1: 8.1, s2: 7.7, s9: 0, s8: 6.6 } } },
  { name: "portée titre : l'épisode répond de lui-même", input: { items: RATED, scope: "item", seriesRatings: { s2: 7.7 } } },
  { name: "portée série, table vide", input: { items: RATED, scope: "series", seriesRatings: {} } },
  { name: "aucune carte", input: { items: [] } },
];

const tags = { Primary: "p", Logo: "l", Thumb: "t" };
const IMAGED: MediaItem[] = [
  it("m1", "Movie", { ImageTags: tags, BackdropImageTags: ["b0", "b1"] }), it("m2", "Movie", { ImageTags: tags }), it("m3", "Movie", { ImageTags: {} }),
  it("m4", "Movie"), it("m5", "Movie", { ImageTags: { Primary: "" }, BackdropImageTags: [""] }), it("m6", "Movie", { BackdropImageTags: [] }),
  it("e1", "Episode", { ImageTags: { Primary: "ep" }, SeriesId: "s1", SeriesPrimaryImageTag: "sp", BackdropImageTags: ["eb"] }),
  it("e2", "Episode", { ImageTags: {}, SeriesId: "s1", BackdropImageTags: ["eb"] }),
  it("e3", "Episode", { ImageTags: {}, SeriesId: "s1", ParentBackdropImageTags: ["pb"], ParentBackdropItemId: "parent" }),
  it("e4", "Episode", { ImageTags: {}, SeriesId: "s1", ParentBackdropImageTags: ["pb"] }),
  it("e5", "Episode", { ImageTags: {}, ParentBackdropImageTags: ["pb"] }),
  it("e6", "Episode", { ImageTags: {}, SeriesId: "s1", SeriesPrimaryImageTag: "sp" }), it("e7", "Episode", { ImageTags: {}, SeriesId: "s1" }),
  it("e8", "Episode", { ImageTags: {} }), it("e9", "Episode"), it("e10", "Episode", { SeriesId: "", ImageTags: { Logo: "" }, ParentLogoItemId: "s1", ParentLogoImageTag: "sl" }),
  it("e11", "Episode", { ParentLogoItemId: "s1" }), it("e12", "Episode", { ParentLogoImageTag: "sl" }),
  it("s1", "Series", { ImageTags: { Logo: "own" }, ParentLogoItemId: "x", ParentLogoImageTag: "y" }),
];
const MODES: Array<PosterImageMode | undefined> = [undefined, "auto", "series"];

describe("fiche — note et images d'une carte — parité", () => {
  parityCases("library/card-ratings.cases.json", RATINGS, ({ items, scope, seriesRatings }) => {
    const known = seriesRatings ? new Map(Object.entries(seriesRatings)) : undefined;
    return {
      ratings: items.map((item) => cardRatingFor(item, scope, known)),
      missingSeriesIds: missingSeriesRatingIds(items, scope, known),
    };
  });
  parityCases(
    "library/card-images.cases.json",
    MODES.map((posterMode) => ({ name: `affiche en mode ${String(posterMode)}`, input: { items: IMAGED, posterMode } })),
    ({ items, posterMode }) => items.map((item) => ({ banner: resolveBannerImage(item), poster: resolvePosterImage(item, posterMode), logo: resolveLogoImage(item) })),
  );
});
