import { beforeEach, describe, expect, it } from "vitest";
import { keepPlace, lastLibrary, placeOf, rememberFor, setLastLibrary } from "./libraryMemory";

describe("où l'on en était dans une bibliothèque", () => {
  beforeEach(() => { rememberFor(null); rememberFor("ada"); });

  it("chacune garde sa place, et ce qu'on ne redit pas reste", () => {
    keepPlace("films", { y: 4200, titles: 800 });
    keepPlace("series", { y: 90 });
    keepPlace("films", { y: 5000 });
    expect(placeOf("films")).toEqual({ y: 5000, titles: 800 });
    expect(placeOf("series").y).toBe(90);
    expect(placeOf("inconnue")).toEqual({ y: 0, titles: 0 });
  });

  it("un autre compte repart de rien ; le même garde tout", () => {
    keepPlace("films", { y: 4200 });
    setLastLibrary("films");
    rememberFor("ada");
    expect(lastLibrary()).toBe("films");
    rememberFor("jules");
    expect(lastLibrary()).toBeNull();
    expect(placeOf("films").y).toBe(0);
  });
});
