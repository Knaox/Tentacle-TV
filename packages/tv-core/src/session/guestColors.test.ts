import { describe, expect, it } from "vitest";
import { FAMILY_PROFILE_COLORS, type FamilyOverviewDto, type FamilyProfileColor } from "@tentacle-tv/shared";
import { GUEST_COLORS, freeGuestColor } from "./guestColors";

/** Une famille dont les profils portent ces couleurs (le reste ne compte pas ici). */
function wearing(...colors: FamilyProfileColor[]): FamilyOverviewDto {
  return { family: { owner: { userId: "o", name: "O" }, role: "owner", profiles: colors.map((color) => ({ color })), pendingInvitations: [], rights: {} } } as unknown as FamilyOverviewDto;
}

describe("les couleurs d'un nouvel invité", () => {
  it("six, toutes du contrat, chacune une fois", () => {
    expect(GUEST_COLORS).toHaveLength(6);
    expect(new Set(GUEST_COLORS).size).toBe(6);
    expect(GUEST_COLORS.every((color) => FAMILY_PROFILE_COLORS.includes(color))).toBe(true);
  });

  it("propose la première libre, jamais une couleur qu'on ne peut pas voir", () => {
    expect(freeGuestColor(null)).toBe("violet");
    expect(freeGuestColor(wearing("violet"))).toBe("teal");
    // Rose et bleu, portés par la famille mais absents de la rangée, ne décalent rien.
    expect(freeGuestColor(wearing("violet", "pink", "blue", "teal"))).toBe("green");
    expect(freeGuestColor(wearing(...GUEST_COLORS))).toBe("violet");
  });
});
