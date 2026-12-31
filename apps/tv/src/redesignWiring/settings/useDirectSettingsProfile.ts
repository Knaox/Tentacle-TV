import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import { ownPinModes } from "@tentacle-tv/tv-core";
import type { SettingsProfile } from "../../redesign/screens/settings/settingsTypes";
import { useDirectAccount } from "../profiles/useDirectAccount";

/**
 * Le compte ouvert SANS serveur Tentacle, tel que Réglages › Compte le montre : « Changer de profil », SON code PIN (gardé
 * et vérifié par le moteur ; un invité n'a pas ce geste), le déjumelage. La gestion de la famille en direct vit pour
 * l'instant sur le mobile et le bureau. `null` avec un serveur Tentacle.
 */
export function useDirectSettingsProfile(): SettingsProfile | null {
  const { t } = useTranslation(["settingsTv", "profilePicker"]);
  const { active, account, pinAvailable } = useDirectAccount();
  return useMemo(() => {
    if (!active) return null;
    const hasPin = account?.hasPin === true;
    return {
      role: t("profilePicker:direct.account"),
      color: (account?.color ?? "violet") as FamilyProfileColor,
      canManage: false,
      manageNeedsPin: false,
      canUnpair: true,
      unpairCaption: t("account.unpairDirect"),
      pin: { hasPin, modes: account && pinAvailable ? ownPinModes(account.familyKind ?? "owner", hasPin) : [] },
    };
  }, [active, account, pinAvailable, t]);
}
