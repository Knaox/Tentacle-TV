import { describe, expect, it } from "vitest";
import { ROW_COMMIT, orderShift, orderTarget, rowFar, rowOffset, rowOutcome } from "./rowRules";

describe("glisser une ligne", () => {
  it("vaut le geste passé 110 points, ou lancée", () => {
    expect(rowOutcome(120, 0, true, true)).toBe("right");
    expect(rowOutcome(-40, -900, true, true)).toBe("left");
    expect(rowOutcome(60, 0, true, true)).toBe("stay");
  });
  it("revient si le doigt repart dans l'autre sens", () => {
    expect(rowOutcome(120, -400, true, true)).toBe("stay");
  });
  it("ne fait rien du côté où il n'y a pas de geste, et y résiste", () => {
    expect(rowOutcome(300, 2000, true, false)).toBe("stay");
    expect(rowOffset(300, true, false)).toBe(24);
    expect(rowOffset(-300, true, false)).toBe(-300);
  });
});

describe("deux gestes du même côté", () => {
  const far = rowFar(390);
  it("le second commence à mi-ligne, bien après le premier, sans aller au bout du bras", () => {
    expect(far).toBe(195);
    expect(rowFar(320)).toBe(ROW_COMMIT + 72);
    expect(rowFar(1024)).toBe(260);
  });
  it("court, le premier ; loin, le second, même en ralentissant", () => {
    expect(rowOutcome(130, 0, true, true, far)).toBe("right");
    expect(rowOutcome(far, 0, true, true, far)).toBe("rightFar");
    expect(rowOutcome(far + 20, -200, true, true, far)).toBe("rightFar");
  });
  it("un élan ne déclenche jamais le second : on ne l'a pas vu", () => {
    expect(rowOutcome(60, 4000, true, true, far)).toBe("right");
  });
  it("rien de ce côté : ni l'un ni l'autre", () => {
    expect(rowOutcome(300, 0, true, false, far)).toBe("stay");
  });
});

describe("ranger", () => {
  it("vise la ligne la plus proche, sans sortir de la liste", () => {
    expect(orderTarget(1, 130, 60, 4)).toBe(3);
    expect(orderTarget(1, 900, 60, 4)).toBe(3);
    expect(orderTarget(1, -900, 60, 4)).toBe(0);
    expect(orderTarget(1, 20, 60, 4)).toBe(1);
  });
  it("les lignes traversées s'écartent d'une place, les autres ne bougent pas", () => {
    expect([0, 1, 2, 3].map((i) => orderShift(i, 0, 2, 60))).toEqual([0, -60, -60, 0]);
    expect([0, 1, 2, 3].map((i) => orderShift(i, 3, 1, 60))).toEqual([0, 60, 60, 0]);
  });
});
