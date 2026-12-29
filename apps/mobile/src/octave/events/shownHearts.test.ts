import { describe, expect, it } from "vitest";
import { withHearts } from "./shownHearts";

const hearts = new Map([["a", true]]);

describe("un cœur changé ailleurs", () => {
  it("se pose sur le titre nommé, où qu'il soit, et laisse les autres rangées telles quelles", () => {
    const other = { key: "jf:b", jellyfinId: "b", favorite: false };
    const page = { name: "Route", rows: [{ track: { key: "jf:a", jellyfinId: "a", favorite: false } }, { track: other }] };
    const next = withHearts(page, hearts);
    expect(next.rows[0]?.track.favorite).toBe(true);
    expect(next.rows[1]).toBe(page.rows[1]);
  });

  it("ne touche ni un renvoi d'artiste sans cœur, ni une page qui n'en montre aucun", () => {
    const page = { artists: [{ name: "A", jellyfinId: "a" }], tracks: [{ jellyfinId: "a", favorite: true }] };
    expect(withHearts(page, hearts)).toBe(page);
    expect(withHearts(null, hearts)).toBeNull();
  });
});
