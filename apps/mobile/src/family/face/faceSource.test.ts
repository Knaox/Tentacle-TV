import { describe, expect, it } from "vitest";
import { faceSource } from "./faceSource";

describe("la photo d'un profil", () => {
  it("la même par le serveur ou droit chez Jellyfin n'a qu'une clé de cache", () => {
    const path = "/Users/a1/Images/Primary?maxWidth=1280&quality=85&tag=t1";
    expect(faceSource(`https://tentacle.test/api/jellyfin${path}`).cacheKey).toBe(path);
    expect(faceSource(`https://jellyfin.test/jellyfin${path}`).cacheKey).toBe(path);
  });
  it("sans version, elle garde son adresse pour clé", () => {
    expect(faceSource("https://j.test/Users/a1/Images/Primary")).toEqual({ uri: "https://j.test/Users/a1/Images/Primary" });
  });
});
