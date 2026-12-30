import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useTentacleConfig, useUserId } from "@tentacle-tv/api-client";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import { RAIL_SWITCH_PROFILE_KEY, tvSessionMode } from "@tentacle-tv/tv-core";
import type { NavSwitcher } from "../../redesign/nav/NavRail";
import { useTvFamilyListing } from "../profiles/useTvFamilyListing";

/**
 * « Changer de profil » dans la barre — sur une TV passée aux profils (Famille)
 * seulement ; ailleurs, rien. Et la couleur du profil ouvert, pour son initiale
 * quand il n'a pas de portrait (`useTvFamilyListing`, une lecture partagée).
 */
export function useProfileSwitcher(): { switcher: NavSwitcher | null; color: FamilyProfileColor | null } {
  const { t } = useTranslation("familyTv");
  const { storage } = useTentacleConfig();
  const listing = useTvFamilyListing();
  const userId = useUserId();
  const profileMode = tvSessionMode(storage) === "profile";
  const label = t("settings.switchProfile");
  const color = (profileMode && listing?.profiles.find((profile) => profile.userId === userId)?.color) || null;
  return useMemo(() => ({ switcher: profileMode ? { key: RAIL_SWITCH_PROFILE_KEY, label } : null, color }), [profileMode, label, color]);
}
