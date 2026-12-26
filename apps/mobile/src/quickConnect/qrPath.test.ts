import { describe, expect, it } from "vitest";
import { qrPath } from "./qrPath";

describe("le tracé d'un QR code", () => {
  it("une suite de modules noirs fait un seul rectangle, marge comprise", () => {
    expect(qrPath({ size: 3, rows: ["110", "000", "101"], quietZone: 4 })).toBe("M4 4h2v1h-2zM4 6h1v1h-1zM6 6h1v1h-1z");
  });
});
