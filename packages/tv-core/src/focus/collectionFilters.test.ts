import { describe, expect, it } from "vitest";
import { applyCollectionOption, COLLECTION_SORTS, collectionSortOption, DEFAULT_COLLECTION_FILTERS, EVENING_KEY } from "./collectionFilters";
import { collectionEntryKey } from "./gridFocus";
import { filterPillPress } from "./libraryFocus";

const base = DEFAULT_COLLECTION_FILTERS;
const sorted = (by: string, from = base) => applyCollectionOption(from, collectionSortOption(by));

describe("Ma liste et Favoris : rangement et tri", () => {
  it("le défaut garde l'ordre d'avant : arrivées récentes d'abord", () => {
    expect(base).toEqual({ sortBy: "DateCreated", sortOrder: "Descending" });
  });

  it("Ma liste s'ouvre sur « Lancer la soirée », les Favoris sur leur première carte", () => {
    const full = { failed: false, empty: false, cards: 7 };
    expect(collectionEntryKey(full, EVENING_KEY)).toBe("pill:evening");
    expect(collectionEntryKey(full, "group:type:movies:0")).toBe("group:type:movies:0");
    expect(collectionEntryKey({ ...full, empty: true, cards: 0 }, EVENING_KEY)).toBe("empty:primary");
    expect(filterPillPress("group")).toBe("openSheet");
  });

  it("les quatre critères du bureau et du mobile, chacun dans son ordre naturel, inversé si on le retouche", () => {
    expect(COLLECTION_SORTS.map((s) => s.value)).toEqual(["DateCreated", "SortName", "ProductionYear", "CommunityRating"]);
    expect(sorted("SortName")).toEqual({ sortBy: "SortName", sortOrder: "Ascending" });
    expect(sorted("CommunityRating").sortOrder).toBe("Descending");
    expect(sorted("SortName", sorted("SortName")).sortOrder).toBe("Descending");
    expect(sorted("DatePlayed")).toBe(base);
  });

  it("« Ranger par » : un rangement connu, le tri gardé", () => {
    const grouped = applyCollectionOption(sorted("SortName"), "alpha");
    expect(grouped).toEqual({ sortBy: "SortName", sortOrder: "Ascending", groupBy: "alpha" });
    expect(applyCollectionOption(grouped, "rating")).toBe(grouped);
  });
});
