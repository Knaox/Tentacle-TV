import { describe, expect, it, vi } from "vitest";

vi.mock("react-native", () => ({ Platform: { OS: "ios", Version: "26" } }));
vi.mock("@tentacle-tv/api-client", () => ({}));
vi.mock("@tentacle-tv/core-native", () => ({}));

import { quantile, summarize } from "./coreBench";

describe("les quantiles du banc de la porte", () => {
  it("rend des mesures réelles, au rang le plus proche", () => {
    const samples = Array.from({ length: 100 }, (_, index) => index + 1);
    expect(quantile(samples, 0.5)).toBe(50);
    expect(quantile(samples, 0.95)).toBe(95);
    expect(quantile([7], 0.95)).toBe(7);
    expect(quantile([], 0.5)).toBe(0);
  });

  it("résume sans se fier à l'ordre d'arrivée", () => {
    expect(summarize("x", [3, 1, 2])).toEqual({ name: "x", count: 3, medianMs: 2, p95Ms: 3, minMs: 1, maxMs: 3 });
  });
});
