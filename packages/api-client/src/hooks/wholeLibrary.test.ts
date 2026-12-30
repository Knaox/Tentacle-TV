import { describe, expect, it, vi } from "vitest";
import { fetchLibraryFacts, fetchRandomTitles, fetchWholeLibrary, type LibraryReader } from "./wholeLibrary";

const MINUTE = 600_000_000;
type Raw = Record<string, unknown>;

/** Un Jellyfin de `titles`, qui rend ses pages et compte ce qu'on lui demande. */
function server(titles: Raw[]) {
  const asked: string[] = [];
  let open = 0;
  let most = 0;
  const fetch = vi.fn(async (url: string) => {
    asked.push(url);
    open += 1;
    most = Math.max(most, open);
    await Promise.resolve();
    open -= 1;
    const query = new URLSearchParams(url.split("?")[1]);
    const [start, limit] = [Number(query.get("StartIndex")), Number(query.get("Limit"))];
    return { Items: titles.slice(start, start + limit), TotalRecordCount: titles.length };
  });
  return { client: { fetch } as unknown as LibraryReader, asked, most: () => most };
}

const films = (count: number, extra: (i: number) => Raw = () => ({})) =>
  Array.from({ length: count }, (_, i): Raw => ({ Id: `f${i}`, Name: `Film ${i}`, Type: "Movie", RunTimeTicks: 90 * MINUTE, ProductionYear: 1990 + (i % 30), Overview: "long", ...extra(i) }));

describe("une bibliothèque lue en entier", () => {
  it("par pages de 300, trois ensemble au plus, dans l'ordre du serveur", async () => {
    const { client, asked, most } = server(films(1200));
    const titles = await fetchWholeLibrary(client, "u", "lib", { sortBy: "SortName", sortOrder: "Ascending" });
    expect(titles.map((t) => t.Id)).toEqual(films(1200).map((t) => t.Id));
    expect(asked).toHaveLength(4);
    expect(most()).toBe(3);
    expect(asked[0]).toContain("SortBy=SortName&SortOrder=Ascending");
    expect(asked[0]).toContain("EnableImageTypes=Primary&ImageTypeLimit=1");
  });

  it("ne garde d'un titre que ce que le mur montre, et laisse les séries vides", async () => {
    const { client } = server([...films(1), { Id: "s0", Type: "Series", RecursiveItemCount: 0 }, { Id: "s1", Type: "Series", RecursiveItemCount: 8 }]);
    const titles = await fetchWholeLibrary(client, "u", "lib", {});
    expect(titles.map((t) => t.Id)).toEqual(["f0", "s1"]);
    expect(titles[0]).not.toHaveProperty("Overview");
  });

  it("les studios ne se demandent que pour une plateforme", async () => {
    const { client, asked } = server(films(1));
    await fetchWholeLibrary(client, "u", "lib", { fields: "grid" });
    await fetchWholeLibrary(client, "u", "lib", { fields: "full" });
    expect(asked[0]).not.toContain("Studios");
    expect(asked[1]).toContain("ProviderIds,Studios");
  });
});

describe("la durée d'une bibliothèque", () => {
  it("celle de tous ses films, et ses décennies, sans image ni champ", async () => {
    const { client, asked } = server(films(601));
    expect(await fetchLibraryFacts(client, "u", "lib")).toEqual({ minutes: 601 * 90, decades: [1990, 2000, 2010] });
    expect(asked).toHaveLength(3);
    expect(asked[0]).toContain("EnableImages=false&EnableUserData=false");
  });

  it("une série n'en a pas ; une bibliothèque vide non plus", async () => {
    expect((await fetchLibraryFacts(server([...films(2), { Type: "Series" }]).client, "u", "lib")).minutes).toBeNull();
    expect(await fetchLibraryFacts(server([]).client, "u", "lib")).toEqual({ minutes: null, decades: [] });
  });
});

describe("un tirage au hasard", () => {
  it("dans les filtres de la page, dans le désordre du serveur", async () => {
    const { client, asked } = server(films(3));
    expect(await fetchRandomTitles(client, "u", "lib", { statusFilter: "IsUnplayed", genreIds: ["g"] }, 30)).toHaveLength(3);
    expect(asked[0]).toContain("SortBy=Random&Limit=30");
    expect(asked[0]).toContain("GenreIds=g");
    expect(asked[0]).toContain("Filters=IsUnplayed");
  });
});
