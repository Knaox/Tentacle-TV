import { describe, expect, it } from "vitest";
import { swapStep } from "./contentSwap";

const still = { sameKey: true, sameItem: true, leaving: false, instant: false };

describe("contentSwap — l'échange d'un contenu unique", () => {
  it("le même contenu : rien ; mis à jour, il change sur place", () => {
    expect(swapStep(still)).toEqual({ show: false, motion: "none" });
    expect(swapStep({ ...still, sameItem: false })).toEqual({ show: true, motion: "none" });
  });

  it("un autre contenu : l'affiché sort d'abord, et les suivants rejoignent sa sortie", () => {
    expect(swapStep({ ...still, sameKey: false, sameItem: false })).toEqual({ show: false, motion: "leave" });
    expect(swapStep({ ...still, sameKey: false, sameItem: false, leaving: true })).toEqual({ show: false, motion: "none" });
  });

  it("A, B, puis A avant la fin de sa sortie : A rentre, il ne reste pas invisible", () => {
    expect(swapStep({ ...still, leaving: true })).toEqual({ show: false, motion: "enter" });
    expect(swapStep({ ...still, sameItem: false, leaving: true })).toEqual({ show: true, motion: "enter" });
  });

  it("sans mouvement : posé d'un coup", () => {
    expect(swapStep({ ...still, sameKey: false, sameItem: false, instant: true })).toEqual({ show: true, motion: "none" });
  });
});
