import { describe, expect, it } from "vitest";
import { NO_SCENE, statusInkAt, type StatusInk } from "./sceneEdge";

describe("l'heure du téléphone, sur une image puis sur une page claire", () => {
  it("blanche sur l'image, à l'encre dès que la page passe dessous, et à l'encre sans image", () => {
    expect(statusInkAt(500, 0, 28, "light")).toBe("light");
    expect(statusInkAt(500, 480, 28, "light")).toBe("dark");
    expect(statusInkAt(NO_SCENE, 0, 28, "light")).toBe("dark");
  });

  it("un doigt qui hésite au bord ne la fait basculer qu'une fois", () => {
    let ink: StatusInk = "light";
    let changes = 0;
    for (const y of [470, 473, 471, 474, 470, 473, 468, 472]) {
      const next = statusInkAt(500, y, 28, ink);
      if (next !== ink) changes += 1;
      ink = next;
    }
    expect(changes).toBe(1);
    expect(statusInkAt(500, 455, 28, ink)).toBe("light");
  });
});
