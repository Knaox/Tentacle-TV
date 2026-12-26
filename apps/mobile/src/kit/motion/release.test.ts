import { describe, expect, it } from "vitest";
import { releaseVelocity } from "./release";

describe("la vitesse au lâcher", () => {
  it("celle du système, quand il en dit une", () => {
    expect(releaseVelocity(1545, 340, { downAt: 0, movedAt: 215 }, 220)).toBe(1545);
  });
  it("zéro en plein mouvement : la moyenne du trajet", () => {
    expect(releaseVelocity(0, 340, { downAt: 1000, movedAt: 1195 }, 1200)).toBeCloseTo(1700);
    expect(releaseVelocity(0, -80, { downAt: 1000, movedAt: 1195 }, 1200)).toBeCloseTo(-400);
  });
  it("tout le geste lu d'un coup : un lancer franc, pas une vitesse folle", () => {
    expect(releaseVelocity(0, 340, { downAt: 1000, movedAt: 1004 }, 1005)).toBe(2400);
  });
  it("zéro après un arrêt : le doigt s'est posé, rien ne part", () => {
    expect(releaseVelocity(0, 340, { downAt: 1000, movedAt: 1200 }, 1360)).toBe(0);
  });
});
