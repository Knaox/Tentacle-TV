import { describe, expect, it } from "vitest";
import { trimTrailingSlashes } from "./trailingSlashes";

describe("trimTrailingSlashes", () => {
  it("retire tous les / finaux, et eux seuls", () => {
    expect(trimTrailingSlashes("http://jellyfin:8096///")).toBe("http://jellyfin:8096");
    expect(trimTrailingSlashes("http://jellyfin:8096/web")).toBe("http://jellyfin:8096/web");
    expect(trimTrailingSlashes("///")).toBe("");
    expect(trimTrailingSlashes("")).toBe("");
  });

  it("reste linéaire sur une longue suite de / suivie d'autre chose", () => {
    const hostile = `${"/".repeat(200_000)}x`;
    const started = Date.now();
    expect(trimTrailingSlashes(hostile)).toBe(hostile);
    expect(Date.now() - started).toBeLessThan(200);
  });
});
