import type { FamilyOverviewDto, FamilyProfileColor } from "@tentacle-tv/shared";
import { managedFamilyOf } from "./familyManage";

/**
 * Les couleurs qu'on propose à la CRÉATION d'un invité depuis la TV : six des
 * huit du contrat (`FAMILY_PROFILE_COLORS`), celles de la maquette et dans son
 * ordre, une rangée qui se lit d'un coup d'œil. Un invité créé ailleurs garde
 * la sienne, rose ou bleue comprise.
 */
export const GUEST_COLORS: readonly FamilyProfileColor[] = ["violet", "teal", "green", "amber", "orange", "red"];

/** La couleur retenue d'emblée : la première qu'aucun profil de la famille ne porte ; toutes prises, la première. */
export function freeGuestColor(overview: FamilyOverviewDto | null | undefined): FamilyProfileColor {
  const family = overview ? managedFamilyOf(overview) : null;
  const taken = new Set(family?.profiles.map((profile) => profile.color));
  return GUEST_COLORS.find((color) => !taken.has(color)) ?? GUEST_COLORS[0];
}
