import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { SETTINGS_AVATAR_KEY, confirmBlur, confirmPress, type OwnPinMode } from "@tentacle-tv/tv-core";
import { ListRow } from "../../list/ListRow";
import { useRemoteHints } from "../../remote/remoteHints";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { ProfileAvatar } from "../profiles/ProfileAvatar";
import { settingChoices, type ChoiceSource } from "./settingsChoices";
import { hostOf, InfoLine, PanelBody, TITLE_BOX, ValueRow } from "./settingsParts";
import type { AccountAction, SettingKey, SettingsAccount } from "./settingsTypes";

/**
 * Compte : qui regarde (portrait, nom, rôle), puis une ligne par geste —
 * changer de profil, gérer les profils, sa photo, son code PIN —, le serveur,
 * et « Déjumeler cet appareil ».
 *
 * Un geste qui fait sortir du compte se confirme SUR PLACE, au second OK : la
 * ligne change ses mots, et la quitter la désarme (tv-core
 * `panels/confirmPress`). Pas de boîte de dialogue : à la télécommande, il
 * faudrait y retrouver le bouton d'annulation. L'état armé est un état
 * d'AFFICHAGE, local à la vue ; `initialArmed` le pose à l'ouverture (banc).
 *
 * TV passée aux profils (`account.profile`) : le serveur s'y lit seulement —
 * en changer passe par le déjumelage, qui n'appartient qu'au profil qui a
 * jumelé la TV. Sans profils, OK sur « Serveur » en change.
 */
export interface AccountPanelProps {
  account: SettingsAccount;
  source: ChoiceSource;
  initialArmed?: AccountAction | null;
  onOpen?: (setting: SettingKey) => void;
  onChangeServer?: () => void;
  onLogout?: () => void;
  onSwitchProfile?: () => void;
  onManageProfiles?: () => void;
  /** SON code PIN : créer (le seul geste offert sans code) ; avec un code, le volet offre les autres. */
  onOwnPin?: (mode: OwnPinMode) => void;
  /** La galerie des avatars (`account.photo`). */
  onChangePhoto?: () => void;
}

export const AccountPanel = memo(function AccountPanel(props: AccountPanelProps) {
  const { account, source, initialArmed = null, onChangeServer, onLogout, onOwnPin, onOpen } = props;
  const { t } = useTranslation(["settingsTv", "pairing", "familyTv", "preferences"]);
  const hints = useRemoteHints();
  const skin = useSkin();
  const profile = account.profile ?? null;
  const [armed, setArmed] = useState<AccountAction | null>(initialArmed);

  const press = useCallback((action: AccountAction) => {
    const step = confirmPress(armed, action);
    setArmed(step.armed);
    if (step.run) (action === "logout" ? onLogout : onChangeServer)?.();
  }, [armed, onChangeServer, onLogout]);
  const leave = useCallback((action: AccountAction) => (focused: boolean) => {
    if (!focused) setArmed((current) => confirmBlur(current, action));
  }, []);

  // Un seul geste possible (créer, sans code) : aucun volet à ouvrir.
  const modes = profile?.pin.modes;
  const openPin = useCallback((setting: SettingKey) => {
    if (modes?.length === 1) onOwnPin?.(modes[0]);
    else onOpen?.(setting);
  }, [modes, onOwnPin, onOpen]);

  const again = t(hints.pressAgainToConfirm);
  const server = hostOf(account.serverUrl);
  return (
    <PanelBody>
      <View style={styles.identity}>
        <ProfileAvatar name={account.name} color={profile?.color ?? null} uri={account.avatarUri} size={150} />
        <View style={styles.names}>
          <Text style={[text.d1, TITLE_BOX, { color: skin.ink }]} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.5}>{account.name}</Text>
          <Text style={[styles.role, { color: skin.ink2 }]} numberOfLines={1}>{profile ? profile.role ?? t("familyTv:settings.kicker") : t("pairing:tvCompteJumele")}</Text>
        </View>
      </View>

      {profile ? <ListRow icon="users" title={t("account.switchProfile")} chevron focusKey="settings:switchProfile" onPress={props.onSwitchProfile} /> : null}
      {profile?.canManage ? <ListRow icon="userGear" title={t("account.manageProfiles")} chevron focusKey="settings:manageProfiles" onPress={props.onManageProfiles} /> : null}
      {account.photo && props.onChangePhoto ? (
        <ListRow icon="image" title={t(account.photo === "change" ? "account.changePhoto" : "account.choosePhoto")} chevron focusKey={SETTINGS_AVATAR_KEY} onPress={props.onChangePhoto} />
      ) : null}
      <ValueRow
        setting="pin"
        icon="lock"
        title={t("account.pin")}
        note={profile?.manageNeedsPin && !profile.pin.hasPin ? t("account.pinToManage") : undefined}
        list={settingChoices("pin", source, t)}
        active={profile?.pin.hasPin}
        onOpen={openPin}
      />
      {profile ? (
        <InfoLine icon="server" label={t("account.server")} value={server} note={profile.canUnpair ? undefined : profile.unpairCaption} />
      ) : (
        <ListRow
          icon="server"
          title={t(armed === "changeServer" ? "account.changeServerConfirm" : "account.server")}
          note={armed === "changeServer" ? again : undefined}
          value={server}
          accessibilityLabel={armed === "changeServer" ? t("account.changeServerConfirm") : `${t("account.changeServer")}, ${server}`}
          focusKey="settings:changeServer"
          onPress={() => press("changeServer")}
          onFocusChange={leave("changeServer")}
        />
      )}
      {profile && !profile.canUnpair ? null : (
        <ListRow
          icon="logout"
          title={t(armed === "logout" ? "account.unpairConfirm" : "account.unpair")}
          note={armed === "logout" ? again : profile?.unpairCaption ?? t("account.unpairPlain")}
          danger
          focusKey="settings:logout"
          onPress={() => press("logout")}
          onFocusChange={leave("logout")}
        />
      )}
    </PanelBody>
  );
});

const styles = StyleSheet.create({
  identity: { flexDirection: "row", alignItems: "center", gap: 34, marginHorizontal: 26, marginBottom: 30 },
  names: { flex: 1 },
  role: { ...fonts.medium, fontSize: 28, lineHeight: 39 },
});
