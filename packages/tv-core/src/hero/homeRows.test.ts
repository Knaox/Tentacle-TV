import { describe, expect, it } from "vitest";
import { tvHomeRowOrder, tvHomeRowShown } from "./homeRows";

const rows = ["resume", "nextUp", "watchlist", "watched", "reco:forYou", "library:films", "reco:inLibrary", "library:courts"].map((key) => ({ key }));
const keys = (list: { key: string }[]) => list.map((row) => row.key);

describe("les rangées de l'Accueil", () => {
  it("le compte n'a rien rangé : l'ordre de l'artefact", () => {
    expect(keys(tvHomeRowOrder(rows, false))).toEqual([
      "resume", "library:films", "library:courts", "watchlist", "reco:forYou", "reco:inLibrary", "nextUp", "watched",
    ]);
  });

  it("le compte a rangé son accueil : son ordre", () => {
    expect(keys(tvHomeRowOrder(rows, true))).toEqual(keys(rows));
  });

  it("« Reprendre » est la bande de la scène, pas une rangée de plus — sauf si la scène montre autre chose", () => {
    expect(tvHomeRowShown("resume", true)).toBe(false);
    expect(tvHomeRowShown("resume", false)).toBe(true);
    expect(tvHomeRowShown("nextUp", true)).toBe(true);
  });
});
