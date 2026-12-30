import { memo } from "react";
import { useTranslation } from "react-i18next";
import type { OwnPinMode } from "@tentacle-tv/tv-core";
import { ListRow } from "../../list/ListRow";
import { GroupTitle } from "./settingsParts";

/**
 * Les profils de la TV (Famille, Apple TV) : « Changer de profil » — la TV
 * quitte ce profil (sa lecture, ses listes, ses réglages ne suivent pas) et
 * revient à « Qui regarde ? » — et, pour le profil du propriétaire,
 * « Gérer les profils ». Un geste simple : rien n'est perdu, le profil se
 * rouvre depuis « Qui regarde ? ».
 *
 * Clés : `settings:switchProfile`, `settings:manageProfiles`.
 */
export const ProfileSection = memo(function ProfileSection({ canManage, onSwitchProfile, onManageProfiles }: {
  canManage: boolean;
  onSwitchProfile?: () => void;
  onManageProfiles?: () => void;
}) {
  const { t } = useTranslation("familyTv");
  return (
    <>
      <ListRow
        icon="users"
        title={t("settings.switchProfile")}
        note={t("settings.switchCaption")}
        chevron
        focusKey="settings:switchProfile"
        onPress={onSwitchProfile}
      />
      {canManage ? <ListRow icon="userGear" title={t("manageProfiles")} chevron focusKey="settings:manageProfiles" onPress={onManageProfiles} /> : null}
    </>
  );
});

/**
 * SON code PIN (propriétaire ou membre — un invité a celui que pose le
 * propriétaire) : son état, et créer, ou changer et retirer. Un profil qui
 * gérerait la famille sans avoir de code (décision du 16/10 : sans code, aucune
 * gestion depuis la TV) n'a pas « Gérer les profils » : la section du code le
 * lui dit (`manageNeedsPin`), juste au-dessus de « Créer un code PIN ».
 *
 * Clés : `settings:pin:<create|change|remove>`.
 */
export const OwnPinSection = memo(function OwnPinSection({ manageNeedsPin = false, pin, onOwnPin }: {
  manageNeedsPin?: boolean;
  pin: { hasPin: boolean; modes: OwnPinMode[] };
  onOwnPin?: (mode: OwnPinMode) => void;
}) {
  const { t } = useTranslation("familyTv");
  if (pin.modes.length === 0) return null;
  return (
    <>
      <GroupTitle title={t("ownPin.title")} note={t(manageNeedsPin && !pin.hasPin ? "ownPin.manageHint" : "ownPin.caption")} />
      {pin.modes.map((mode, index) => (
        <ListRow
          key={mode}
          icon={mode === "remove" ? "trash" : "lock"}
          title={t(`ownPin.${mode}`)}
          // L'état se dit une fois, sur le premier geste.
          value={index === 0 ? t(pin.hasPin ? "ownPin.on" : "ownPin.off") : undefined}
          valueActive={pin.hasPin}
          focusKey={`settings:pin:${mode}`}
          onPress={onOwnPin ? () => onOwnPin(mode) : undefined}
        />
      ))}
    </>
  );
});
