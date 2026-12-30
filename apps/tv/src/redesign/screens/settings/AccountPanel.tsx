import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { SETTINGS_AVATAR_KEY, confirmBlur, confirmPress, type OwnPinMode } from "@tentacle-tv/tv-core";
import { ListRow } from "../../list/ListRow";
import { useRemoteHints } from "../../remote/remoteHints";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { ProfileAvatar } from "../profiles/ProfileAvatar";
import { OwnPinSection, ProfileSection } from "./ProfileSection";
import { GroupTitle, InfoLine } from "./settingsParts";
import type { AccountAction, SettingsAccount } from "./settingsTypes";

/**
 * L'onglet Compte : qui regarde (portrait, nom, rôle), ce qu'on peut faire de
 * son profil, où il vit (serveur, appareil), et comment cesser de l'être —
 * « Changer de serveur » et « Déjumeler cet appareil », à DOUBLE appui : le
 * premier arme (« Confirmer — … », « Confirmer le déjumelage », et la ligne
 * dit d'appuyer de nouveau), le second exécute, et quitter la ligne désarme.
 * Pas de boîte de dialogue : à la télécommande, il faudrait y retrouver le
 * bouton d'annulation. Le déjumelage garde l'action et la clé de focus
 * `logout` de l'ancienne « Déconnexion ».
 *
 * L'état armé est un état d'AFFICHAGE, local à la vue ; `initialArmed` le
 * pose à l'ouverture (banc). Branchement : `useAccountActions`, deux
 * déjumelages complets (`unpairDevice`) — le changement de serveur oublie en
 * plus l'adresse.
 *
 * « Changer la photo » (« Choisir une photo » sans photo) ouvre la galerie des
 * avatars — face à un serveur qui le permet (`account.photo`).
 *
 * TV passée aux profils (Famille, `account.profile`) : EN TÊTE « Changer de
 * profil » et « Gérer les profils » (`ProfileSection`) ; « Changer de serveur »
 * s'efface — il passe par un déjumelage — et « Déjumeler » n'appartient qu'au
 * profil du propriétaire.
 */

export interface AccountPanelProps {
  account: SettingsAccount;
  initialArmed?: AccountAction | null;
  onChangeServer?: () => void;
  onLogout?: () => void;
  onSwitchProfile?: () => void;
  onManageProfiles?: () => void;
  /** SON code PIN : créer, changer, retirer. */
  onOwnPin?: (mode: OwnPinMode) => void;
  /** La galerie des avatars : « Changer la photo » / « Choisir une photo » (`account.photo`). */
  onChangePhoto?: () => void;
}

export const AccountPanel = memo(function AccountPanel(props: AccountPanelProps) {
  const { account, initialArmed = null, onChangeServer, onLogout } = props;
  const { t } = useTranslation(["pairing", "nav", "common", "preferences", "familyTv", "avatars"]);
  const hints = useRemoteHints();
  const skin = useSkin();
  const profile = account.profile ?? null;
  const [armed, setArmed] = useState<AccountAction | null>(initialArmed);

  // Le double appui : la règle de tv-core (`panels/confirmPress`).
  const press = useCallback((action: AccountAction) => {
    const step = confirmPress(armed, action);
    setArmed(step.armed);
    if (step.run) (action === "logout" ? onLogout : onChangeServer)?.();
  }, [armed, onChangeServer, onLogout]);

  const leave = useCallback((action: AccountAction) => (focused: boolean) => {
    if (!focused) setArmed((current) => confirmBlur(current, action));
  }, []);

  const confirm = (label: string) => `${t("common:confirm")} — ${label}`;
  const caption = profile?.unpairCaption ?? t("pairing:tvUnpairCaption");

  return (
    <View>
      <View style={styles.identity}>
        <ProfileAvatar name={account.name} color={profile?.color ?? null} uri={account.avatarUri} size={150} />
        <View style={styles.names}>
          <Text style={[text.d1, { color: skin.ink }]} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.5}>{account.name}</Text>
          <Text style={[styles.role, { color: skin.ink2 }]}>{profile ? profile.role ?? t("familyTv:settings.kicker") : t("pairing:tvCompteJumele")}</Text>
        </View>
      </View>

      {/* En tête : changer de profil est le geste le plus fréquent d'une TV de famille. */}
      {profile ? (
        <ProfileSection canManage={profile.canManage} onSwitchProfile={props.onSwitchProfile} onManageProfiles={props.onManageProfiles} />
      ) : null}
      {account.photo && props.onChangePhoto ? (
        <ListRow
          icon="image"
          title={t(account.photo === "change" ? "avatars:tv.change" : "avatars:tv.choose")}
          chevron
          focusKey={SETTINGS_AVATAR_KEY}
          onPress={props.onChangePhoto}
        />
      ) : null}
      {profile ? <OwnPinSection manageNeedsPin={profile.manageNeedsPin} pin={profile.pin} onOwnPin={props.onOwnPin} /> : null}

      <View style={styles.infos}>
        <InfoLine icon="server" label={t("pairing:tvServeur")} value={account.serverUrl} />
        <InfoLine icon="tv" label={t("pairing:tvPlateforme")} value={account.deviceLabel} />
      </View>

      <GroupTitle title={t("pairing:tvOublierTitre")} note={profile && !profile.canUnpair ? caption : undefined} />
      {profile ? null : (
        <ListRow
          icon={armed === "changeServer" ? "alert" : "server"}
          title={armed === "changeServer" ? confirm(t("nav:changeServer")) : t("nav:changeServer")}
          note={armed === "changeServer" ? t(hints.pressAgainToConfirm) : undefined}
          focusKey="settings:changeServer"
          onPress={() => press("changeServer")}
          onFocusChange={leave("changeServer")}
        />
      )}
      {profile && !profile.canUnpair ? null : (
        <ListRow
          icon={armed === "logout" ? "alert" : "logout"}
          title={armed === "logout" ? t("pairing:tvUnpairConfirm") : t("pairing:tvUnpairDevice")}
          note={armed === "logout" ? t(hints.unpairAgain) : caption}
          danger
          focusKey="settings:logout"
          onPress={() => press("logout")}
          onFocusChange={leave("logout")}
        />
      )}
    </View>
  );
});

const styles = StyleSheet.create({
  identity: { flexDirection: "row", alignItems: "center", gap: 34, marginHorizontal: 26, marginBottom: 34 },
  names: { flex: 1, gap: 10 },
  role: { ...fonts.medium, fontSize: 28, lineHeight: 38 },
  infos: { marginTop: 18 },
});
