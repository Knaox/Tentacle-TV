import { describe, expect, it } from "vitest";
import { actionsWidth, HEAD_ACTIONS, HEAD_GAP, splitActions, titleBox } from "./headGeometry";

const W = 375 - 32;
const BACK = 42;

describe("le titre d'un en-tête", () => {
  it("est au milieu de l'écran tant qu'il y tient", () => {
    const box = titleBox(W, BACK, actionsWidth(1), 120);
    expect(box.left + box.width / 2).toBe(W / 2);
  });
  it("ne passe jamais sous le retour ni sous les gestes, si long soit-il", () => {
    for (let count = 0; count <= HEAD_ACTIONS.phone; count++) for (let natural = 10; natural < 900; natural += 13) {
      const right = actionsWidth(count);
      const box = titleBox(W, BACK, right, natural);
      expect(box.left).toBeGreaterThanOrEqual(BACK + HEAD_GAP);
      expect(box.left + box.width).toBeLessThanOrEqual(W - (right ? right + HEAD_GAP : 0) + 1e-9);
    }
  });
  it("trois gestes et 375 points : il lui reste de quoi se lire", () => {
    expect(titleBox(W, BACK, actionsWidth(HEAD_ACTIONS.phone), 900).width).toBeGreaterThan(140);
  });
  it("sans retour ni geste, toute la largeur", () => {
    expect(titleBox(W, 0, 0, 900)).toEqual({ left: 0, width: W });
  });
});

describe("les gestes d'un en-tête", () => {
  it("tiennent : tous se voient", () => {
    expect(splitActions(["a", "b"], 2, 3)).toEqual({ shown: ["a", "b"], tucked: [] });
    expect(splitActions(["a", "b", "c"], 0, 3)).toEqual({ shown: ["a", "b", "c"], tucked: [] });
  });
  it("trop nombreux : les premiers restent, les autres vont sous « ⋯ »", () => {
    expect(splitActions(["modifier", "garder", "aimer"], 1, 3)).toEqual({ shown: ["modifier", "garder"], tucked: ["aimer"] });
    expect(splitActions(["a", "b", "c", "d"], 0, 3)).toEqual({ shown: ["a", "b"], tucked: ["c", "d"] });
  });
});
