import { describe, expect, it } from "vitest";
import { SETTINGS_SECTIONS } from "@tentacle-tv/shared";
import { findSection, groupsHere, ME_SECTIONS, NOT_A_ROW, sectionsHere } from "./plan";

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
    expect(sectionsHere({ theme: "device", about: null }).map((section) => section.id)).toEqual(["appearance", "help"]);
  });

  it("range les pages en groupes, sans groupe vide ni page oubliée", () => {
    const all = Object.fromEntries(ME_SECTIONS.flatMap(({ entries }) => entries).map((entry) => [entry, null]));
    const groups = groupsHere(all);
    expect(groups.map(({ id }) => id)).toEqual(["watch", "taste", "you"]);
    expect(groups.flatMap(({ sections }) => sections)).toEqual([...ME_SECTIONS]);
    expect(groupsHere({ theme: null }).map(({ id }) => id)).toEqual(["taste"]);
  });

  it("retrouve une page par son nom d'avant", () => {
    expect(findSection("on-device")?.id).toBe("offline");
    expect(findSection("personalization")?.id).toBe("home");
    expect(findSection("colors")?.id).toBe("appearance");
    expect(findSection("appearance")?.id).toBe("appearance");
    expect(findSection("server")?.id).toBe("account");
    expect(findSection("rien")).toBeUndefined();
  });
});
