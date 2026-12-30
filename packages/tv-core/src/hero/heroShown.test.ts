import { describe, expect, it } from "vitest";
import { HERO_MAX_ITEMS, heroShown } from "./heroShown";

describe("le titre de la scène", () => {
  it("cinq titres au plus", () => {
    expect(HERO_MAX_ITEMS).toBe(5);
  });

  it("celui que la bande vise dès que son art est réglé, sinon le précédent ; plus rien sans titre", () => {
    const settled = (id: string) => id !== "pending";
    expect(heroShown("a", "b", 3, settled)).toBe("b");
    expect(heroShown("a", "pending", 3, settled)).toBe("a");
    expect(heroShown(null, "pending", 3, settled)).toBeNull();
    expect(heroShown("a", null, 0, settled)).toBeNull();
  });
});
