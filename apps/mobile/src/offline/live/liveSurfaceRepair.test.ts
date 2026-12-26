import { describe, expect, it } from "vitest";
import { redrawOnMove, retryNow, wantsMoreTime } from "./liveSurfaceRepair";

describe("le suivi en direct, refusé puis reposé", () => {
  it("passe derrière : l'état du moment se publie, refusé ou non", () => {
    expect(redrawOnMove("background", true, "shown")).toBe(true);
    expect(redrawOnMove("inactive", true, "refused")).toBe(true);
    expect(redrawOnMove("background", false, "shown")).toBe(false);
  });

  it("revient devant : seulement ce que le système avait refusé", () => {
    expect(redrawOnMove("active", true, "refused")).toBe(true);
    expect(redrawOnMove("active", true, "shown")).toBe(false);
    expect(redrawOnMove("unknown", true, "refused")).toBe(false);
  });

  it("balayée par la personne : plus rien pour ce lot", () => {
    for (const place of ["active", "inactive", "background"] as const) expect(redrawOnMove(place, true, "dismissed")).toBe(false);
  });

  it("un refus devant se retente, sans insister", () => {
    expect(retryNow("active", "refused", 10_000)).toBe(true);
    expect(retryNow("active", "refused", 9_000)).toBe(false);
    expect(retryNow("background", "refused", 60_000)).toBe(false);
    expect(retryNow("active", "shown", 60_000)).toBe(false);
  });

  it("derrière, on garde du temps tant que rien n'est mesuré", () => {
    expect(wantsMoreTime("background", "estimating")).toBe(true);
    expect(wantsMoreTime("background", "finalizing")).toBe(true);
    expect(wantsMoreTime("background", "transferring")).toBe(false);
    expect(wantsMoreTime("active", "estimating")).toBe(false);
    expect(wantsMoreTime("background", null)).toBe(false);
  });
});
