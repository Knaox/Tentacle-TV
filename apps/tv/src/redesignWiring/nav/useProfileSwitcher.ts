import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useTentacleConfig, useUserId } from "@tentacle-tv/api-client";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import { RAIL_SWITCH_PROFILE_KEY, tvSessionMode } from "@tentacle-tv/tv-core";
import type { NavSwitcher } from "../../redesign/nav/NavRail";
import { useDirectAccount } from "../profiles/useDirectAccount";
import { useTvFamilyListing } from "../profiles/useTvFamilyListing";

/**
 * « Changer de profil » dans la barre — sur une TV passée aux profils (Famille),
 * ou sans serveur Tentacle ; ailleurs, rien. Et la couleur du profil ouvert, pour son initiale
 * quand il n'a pas de portrait (`useTvFamilyListing`, une lecture partagée).
 */
export function useProfileSwitcher(): { switcher: NavSwitcher | null; color: FamilyProfileColor | null } {
  const { t } = useTranslation("familyTv");
  const { storage } = useTentacleConfig();
  const listing = useTvFamilyListing();
  const userId = useUserId();
  const profileMode = tvSessionMode(storage) === "profile";
  const label = t("settings.switchProfile");
  // Sans serveur Tentacle : les comptes Jellyfin de cette TV, et la couleur que le moteur donne à celui qui est ouvert.
  const direct = useDirectAccount();
  const switches = profileMode || direct.active;
  const color = (profileMode ? listing?.profiles.find((profile) => profile.userId === userId)?.color : direct.account?.color as FamilyProfileColor | undefined) ?? null;
  return useMemo(() => ({ switcher: switches ? { key: RAIL_SWITCH_PROFILE_KEY, label } : null, color }), [switches, label, color]);
}
