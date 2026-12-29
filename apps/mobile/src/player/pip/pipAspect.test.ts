import { describe, expect, it } from "vitest";
import { pipAspect } from "./pipAspect";

describe("image dans l'image : le format", () => {
  it("garde celui de l'image, borné à ce qu'Android accepte", () => {
    expect(pipAspect(1920, 1080)).toEqual({ width: 1920, height: 1080 });
    expect(pipAspect(3000, 1000)).toEqual({ width: 239, height: 100 });
    expect(pipAspect(500, 2000)).toEqual({ width: 100, height: 239 });
    expect(pipAspect()).toEqual({ width: 16, height: 9 });
  });
});
