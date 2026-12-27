import { describe, expect, it } from "vitest";
import { SETTINGS_SECTIONS } from "@tentacle-tv/shared";
import { findSection, ME_SECTIONS, NOT_A_ROW, sectionsHere } from "./plan";

const catalog = SETTINGS_SECTIONS.flatMap((section) => section.groups.flatMap((group) => group.entries))
  .filter((entry) => !entry.platforms || entry.platforms.includes("mobile")).map((entry) => entry.id as string);

describe("la mise en pages de « Moi »", () => {
  it("range chaque réglage du catalogue dans UNE page : aucun ne se perd", () => {
    const placed = ME_SECTIONS.flatMap((section) => section.entries);
    expect(new Set(placed).size).toBe(placed.length);
    expect([...new Set(catalog)].filter((id) => !placed.includes(id) && !NOT_A_ROW.has(id))).toEqual([]);
    expect(placed.filter((id) => !catalog.includes(id))).toEqual([]);
  });

  it("ne montre pas une page que ce serveur ou ce mode vide", () => {
    expect(sectionsHere({ theme: "device", about: null }).map((section) => section.id)).toEqual(["playback", "colors", "help"]);
  });

  it("retrouve une page par son nom d'avant", () => {
    expect(findSection("on-device")?.id).toBe("offline");
    expect(findSection("personalization")?.id).toBe("home");
    expect(findSection("rien")).toBeUndefined();
  });
});
