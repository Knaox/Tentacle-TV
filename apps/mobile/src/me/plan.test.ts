import { describe, expect, it } from "vitest";
import { findSection, isHere } from "./plan";

describe("les pages de « Moi »", () => {
  it("retrouve une page par son nom d'avant", () => {
    expect(findSection("on-device")?.id).toBe("offline");
    expect(findSection("personalization")?.id).toBe("home");
    expect(findSection("colors")?.id).toBe("appearance");
    expect(findSection("appearance")?.id).toBe("appearance");
    expect(findSection("server")?.id).toBe("account");
    expect(findSection("rien")).toBeUndefined();
    expect(findSection("toString")).toBeUndefined();
    expect(findSection(null)).toBeUndefined();
  });

  it("une page que le moteur ne cite pas n'existe pas ici", () => {
    const groups = [{ id: "taste" as const, sections: ["appearance" as const] }];
    expect(isHere(groups, "appearance")).toBe(true);
    expect(isHere(groups, "offline")).toBe(false);
  });
});
