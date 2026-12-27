import { describe, expect, it } from "vitest";
import { firstRunStage } from "./firstRunStage";

describe("le premier lancement", () => {
  const due = ["homeRows", "photoSetup"] as const;

  it("guette son tour, puis montre ses étapes une à une", () => {
    expect(firstRunStage(due, -1, true)).toEqual({ step: null, waiting: true });
    expect(firstRunStage(due, 1, true)).toEqual({ step: "photoSetup", waiting: false });
    expect(firstRunStage(due, 2, true)).toEqual({ step: null, waiting: false });
  });

  it("serveur coupé : ne s'ouvre pas par-dessus l'accueil hors ligne, et s'efface s'il était ouvert", () => {
    expect(firstRunStage(due, -1, false)).toEqual({ step: null, waiting: false });
    expect(firstRunStage(due, 0, false)).toEqual({ step: null, waiting: false });
  });

  it("n'a rien à montrer tant que le moteur n'a pas tranché, ou s'il n'y a pas d'étape", () => {
    expect(firstRunStage(null, -1, true).waiting).toBe(false);
    expect(firstRunStage([], -1, true).waiting).toBe(false);
  });
});
