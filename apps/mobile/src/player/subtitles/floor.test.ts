import { describe, expect, it } from "vitest";
import { positionAbove } from "./floor";

const WIDE = { width: 1920, height: 1080 };
const LAND = { width: 852, height: 393 };

describe("les sous-titres au-dessus des commandes", () => {
  it("couché, ils remontent juste ce qu'il faut", () => {
    const position = positionAbove(94, 100, LAND, WIDE);
    expect(position).toBe(81);
    // Leur dernière ligne : au-dessus de la barre, sous le bouton du milieu.
    const bottom = 393 * ((100 - position) / 100 + 34 / 720);
    expect(bottom).toBeGreaterThanOrEqual(92);
    expect(bottom).toBeLessThan(100);
  });

  it("commandes parties, ils reprennent la place choisie", () => {
    expect(positionAbove(0, 100, LAND, WIDE)).toBe(100);
    expect(positionAbove(0, 85, LAND, WIDE)).toBe(85);
  });

  it("debout, l'image finit au-dessus des commandes : rien ne bouge", () => {
    expect(positionAbove(120, 100, { width: 393, height: 852 }, WIDE)).toBe(100);
  });

  it("une place déjà plus haute se garde", () => {
    expect(positionAbove(94, 60, LAND, WIDE)).toBe(60);
  });

  it("l'image pas encore connue : la place choisie", () => {
    expect(positionAbove(94, 100, LAND, null)).toBe(100);
  });
});
