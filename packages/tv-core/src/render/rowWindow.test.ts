import { describe, expect, it } from "vitest";
import { inRowWindow, ROW_WINDOW, rowWindowAt, type RowWindow } from "./rowWindow";

const TOTAL = 20;
const size = ({ start, end }: RowWindow) => end - start + 1;

describe("les rangées montées d'une page", () => {
  it("à l'arrivée, le focus sur la scène : les trois premières", () => {
    expect(rowWindowAt(null, -1, TOTAL)).toEqual({ start: 0, end: 2 });
    expect(rowWindowAt(null, -1, 1)).toEqual({ start: 0, end: 0 });
    expect(size(rowWindowAt(null, -1, 0))).toBe(0);
  });

  it("en descendant, la rangée suivante est toujours montée, et la page n'en porte jamais plus de neuf", () => {
    let window = rowWindowAt(null, -1, TOTAL);
    for (let rank = 0; rank < TOTAL; rank++) {
      // La rangée où le focus arrive était montée AVANT lui.
      expect(inRowWindow(window, rank)).toBe(true);
      window = rowWindowAt(window, rank, TOTAL);
      expect(size(window)).toBeLessThanOrEqual(ROW_WINDOW.keep + ROW_WINDOW.ahead + 1);
    }
    for (let rank = TOTAL - 1; rank >= 0; rank--) {
      expect(inRowWindow(window, rank)).toBe(true);
      window = rowWindowAt(window, rank, TOTAL);
    }
  });

  it("un aller-retour d'une rangée ne monte ni ne démonte rien", () => {
    const down = rowWindowAt(rowWindowAt(null, 7, TOTAL), 8, TOTAL);
    expect(rowWindowAt(down, 7, TOTAL)).toBe(down);
    expect(rowWindowAt(down, 8, TOTAL)).toBe(down);
  });

  it("une liste qui raccourcit ne laisse pas de rangée fantôme", () => {
    expect(rowWindowAt({ start: 4, end: 12 }, 5, 7)).toEqual({ start: 3, end: 6 });
  });
});
