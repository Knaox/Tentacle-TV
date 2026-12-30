import { describe, expect, it } from "vitest";
import { trailerKicker } from "./trailerKicker";

const t = (key: string, options: Record<string, unknown> = {}) =>
  key === "player:tv.trailerVersion" ? `Bande-annonce, ${String(options.version)}` : "Bande-annonce";
const kicker = (name: string | undefined, locale = "fr") => trailerKicker(name, ["Tears of Steel"], locale, t);

describe("la ligne au-dessus du titre d'une bande-annonce", () => {
  it("dit la version que son nom annonce", () => {
    expect(kicker("Bande-annonce VOSTFR")).toBe("Bande-annonce, VOSTFR");
    expect(kicker("Bande-annonce VF")).toBe("Bande-annonce, VF");
  });

  it("sans version connue, ou dans une autre langue : « Bande-annonce »", () => {
    expect(kicker(undefined)).toBe("Bande-annonce");
    expect(kicker("Tears of Steel, Official Trailer")).toBe("Bande-annonce");
    expect(kicker("Bande-annonce VOSTFR", "en")).toBe("Bande-annonce");
  });

  it("un bonus garde son nom", () => {
    expect(kicker("Les coulisses du tournage")).toBe("Les coulisses du tournage");
  });
});
