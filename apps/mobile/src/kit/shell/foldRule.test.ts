import { describe, expect, it } from "vitest";
import { nextFold, UNFOLDED, type FoldState } from "./foldRule";

const run = (from: FoldState, ys: number[], gap = 500) => ys.reduce((s, y) => nextFold(s, y, gap), from);

describe("la barre se replie", () => {
  it("en descendant, après 44 points, jamais en haut de la page", () => {
    expect(run(UNFOLDED, [20, 40, 58]).folded).toBe(false);
    expect(run(UNFOLDED, [20, 40, 70, 90]).folded).toBe(true);
  });
  it("et revient dès qu'on remonte de 26 points", () => {
    const down = run(UNFOLDED, [50, 100, 300]);
    expect(run(down, [290, 280]).folded).toBe(true);
    expect(run(down, [290, 270]).folded).toBe(false);
  });
  it("un doigt qui tremble ne la fait pas battre", () => {
    const down = run(UNFOLDED, [50, 100, 300]);
    expect(run(down, [290, 300, 288, 299, 285]).folded).toBe(true);
  });
  it("revenue en haut, elle est là, même lentement", () => {
    expect(run(run(UNFOLDED, [100, 300]), [290, 280, 59]).folded).toBe(false);
  });
  it("le rebond du bas de page ne la rappelle pas", () => {
    const down = run(UNFOLDED, [100, 900]);
    expect(run(down, [930, 880], 0).folded).toBe(true);
  });
});
