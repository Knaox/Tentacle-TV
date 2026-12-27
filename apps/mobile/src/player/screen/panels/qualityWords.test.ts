import { describe, expect, it } from "vitest";
import { bitrateText, sourceText } from "./qualityWords";

describe("les mots du panneau Qualité", () => {
  it("un débit s'écrit comme on le lit", () => {
    expect(bitrateText(20_000_000, "fr")).toBe("20 Mb/s");
    expect(bitrateText(2_500_000, "fr-FR")).toBe("2,5 Mb/s");
    expect(bitrateText(2_500_000, "en")).toBe("2.5 Mb/s");
  });

  it("la source dit sa définition, sa plage, son son", () => {
    expect(sourceText({ resolution: "4K", isHDR: true, isDolbyVision: true, isDolbyAtmos: true })).toBe("4K, Dolby Vision, Atmos");
    expect(sourceText({ resolution: "1080p", isHDR: true, isDolbyVision: false, isDolbyAtmos: false })).toBe("1080p, HDR");
    expect(sourceText(null)).toBe("");
  });
});
