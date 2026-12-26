import { beforeEach, describe, expect, it, vi } from "vitest";

const loadAsync = vi.fn();
vi.mock("expo-image", () => ({ Image: { loadAsync } }));
vi.mock("@tentacle-tv/core-native", () => ({ readPixels: async (picture: string) => `pixels de ${picture}` }));

describe("les pixels d'une image", () => {
  beforeEach(() => { vi.resetModules(); loadAsync.mockReset(); });

  it("la première image passe seule, les suivantes ensemble", async () => {
    let arrive: (picture: string) => void = () => undefined;
    loadAsync.mockImplementationOnce(() => new Promise((resolve) => { arrive = resolve; })).mockImplementation(async ({ uri }) => uri);
    const { picturePixels } = await import("./picturePixels");
    const all = Promise.all(["a", "b", "c"].map((url) => picturePixels(url, 96)));
    await new Promise((resolve) => setTimeout(resolve, 5));
    expect(loadAsync).toHaveBeenCalledTimes(1);
    arrive("a");
    expect(await all).toEqual(["pixels de a", "pixels de b", "pixels de c"]);
  });

  it("une première image illisible ne retient pas les autres", async () => {
    loadAsync.mockRejectedValueOnce(new Error("404")).mockResolvedValue("b");
    const { picturePixels } = await import("./picturePixels");
    await expect(picturePixels("a", 96)).rejects.toThrow("404");
    expect(await picturePixels("b", 96)).toBe("pixels de b");
  });
});
