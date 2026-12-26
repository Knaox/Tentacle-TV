import { beforeEach, describe, expect, it, vi } from "vitest";

let native: { readPixels: ReturnType<typeof vi.fn> } | null = null;

vi.mock("expo", () => ({ requireOptionalNativeModule: () => native }));

beforeEach(() => {
  vi.resetModules();
  native = null;
});

describe("les pixels d'une image", () => {
  it("se lisent à la taille où le moteur les prend", async () => {
    native = { readPixels: vi.fn(async () => "AAAA") };
    const { PIXELS_SIDE, readPixels } = await import("./pixels");
    const image = {};
    expect(await readPixels(image)).toBe("AAAA");
    expect(native.readPixels).toHaveBeenCalledWith(image, PIXELS_SIDE);
  });

  it("sont vides, sans lever, pour une image illisible ou un binaire d'avant", async () => {
    const { readPixels } = await import("./pixels");
    expect(await readPixels({})).toBe("");
    native = { readPixels: vi.fn(async () => Promise.reject(new Error("illisible"))) };
    expect(await readPixels({})).toBe("");
  });
});
