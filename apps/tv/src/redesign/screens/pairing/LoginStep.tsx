import { memo, useRef } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { loginKeyboardSubmits, loginSubmitPress } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { Icon } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts } from "../../theme/tokens";
import { useRemoteHints } from "../../remote/remoteHints";
import { FormStage } from "./FormStage";
import { PairingError } from "./PairingError";
import { PairingField, type PairingFieldHandle } from "./PairingField";
import type { LoginError } from "./pairingTypes";
import { spacedCode } from "./spacedCode";

/**
 * L'identifiant et le mot de passe, après le serveur saisi à la main : le
 * serveur visé (on sait à QUI on donne son mot de passe), les deux champs,
 * l'erreur de la connexion sous eux, puis « Se connecter » et le recours,
 * « Jumeler avec un code » (le code du serveur ; absent sans `onUseCode`).
 * `quickCode` : le code de connexion rapide d'un Jellyfin en direct. La croix Retour, en haut à gauche, est posée par `PairingView`.
 *
 * Un clavier ne s'ouvre que sur un appui : OK sur un champ, ou « Se
 * connecter », qui ouvre le premier champ vide au lieu d'envoyer un
 * formulaire incomplet. Valider un clavier n'envoie que si les DEUX champs
 * sont remplis ; sinon il se referme, et BAS mène au champ suivant. Pas
 * d'enchaînement automatique : différé d'une seconde (le temps que le
 * premier clavier se retire), il rouvrait un clavier que l'utilisateur
 * venait d'ouvrir lui-même — « il repop » (essai réel).
 *
 * Branchement : `pairWithPassword` (tv-core) ; son verdict arrive dans
 * `error`. L'intégration vide le mot de passe dès l'envoi. Groupe de focus :
 * `pairing:actions` (les deux boutons, côte à côte sous les champs).
 */

export const LoginStep = memo(function LoginStep({
  serverUrl,
  username,
  password,
  signingIn,
  error,
  onChangeUsername,
  onChangePassword,
  quickCode,
  onSubmit,
  onUseCode,
}: {
  serverUrl: string;
  username: string;
  password: string;
  signingIn: boolean;
  error: LoginError | null;
  quickCode?: string | null;
  onChangeUsername?: (username: string) => void;
  onChangePassword?: (password: string) => void;
  onSubmit?: () => void;
  onUseCode?: () => void;
}) {
  const { t } = useTranslation(["auth", "pairing"]);
  const skin = useSkin();
  const hints = useRemoteHints();
  const usernameField = useRef<PairingFieldHandle>(null);
  const passwordField = useRef<PairingFieldHandle>(null);
  // « Se connecter » et la validation d'un clavier : la règle de tv-core (`session/loginForm`).
  const submit = () => {
    const press = loginSubmitPress({ username, password });
    if (press === "openUsername") usernameField.current?.open();
    else if (press === "openPassword") passwordField.current?.open();
    else onSubmit?.();
  };
  const submitIfComplete = () => {
    if (loginKeyboardSubmits({ username, password })) onSubmit?.();
  };

  return (
    <FormStage title={t("auth:connectToAccount")} titleMax={96} note={t("pairing:tvLoginSubtitle")} crying={error !== null} hint={t(hints.loginTyping)}>
      <View style={styles.server}>
        <Icon name="server" size={28} color={colors.textTertiary} />
        <Text style={styles.serverUrl} numberOfLines={1}>{serverUrl}</Text>
      </View>
      {quickCode ? (
        <View style={[styles.quick, { backgroundColor: skin.fill }]}>
          <View style={styles.quickText}>
            <Text style={[styles.quickTitle, { color: skin.ink }]}>{t("pairing:quick.nameJellyfin")}</Text>
            <Text style={[styles.quickHint, { color: skin.ink3 }]}>{t("pairing:tvJellyfinQuickHint")}</Text>
          </View>
          <Text style={[styles.quickCode, { color: skin.ink }]}>{spacedCode(quickCode)}</Text>
        </View>
      ) : null}
      <View style={styles.fields}>
        <PairingField
          ref={usernameField}
          focusKey="pairing:username"
          icon="user"
          label={t("auth:username")}
          value={username}
          placeholder={t("pairing:tvUsernamePlaceholder")}
          keyboard={{ textContentType: "username", autoComplete: "username", returnKeyType: "done" }}
          onChangeText={onChangeUsername}
          onSubmitEditing={submitIfComplete}
        />
        <PairingField
          ref={passwordField}
          secure
          focusKey="pairing:password"
          icon="lock"
          label={t("auth:password")}
          value={password}
          placeholder={t("pairing:tvPasswordPlaceholder")}
          keyboard={{ textContentType: "password", autoComplete: "password", returnKeyType: "done" }}
          onChangeText={onChangePassword}
          onSubmitEditing={submitIfComplete}
        />
      </View>
      {error ? <PairingError message={loginMessage(t, error)} /> : null}
      <FocusGroup focusKey="pairing:actions" style={styles.actions}>
        <PillButton
          variant="brand"
          label={signingIn ? t("auth:signingIn") : t("auth:signIn")}
          focusKey="pairing:signIn"
          onPress={signingIn ? undefined : submit}
        />
        {quickCode === undefined ? (
          <PillButton icon="phone" label={t("pairing:pairWithCode")} focusKey="pairing:useCode" onPress={signingIn ? undefined : onUseCode} />
        ) : null}
      </FocusGroup>
    </FormStage>
  );
});

/** Chaque refus a sa phrase, qui dit quoi faire. */
function loginMessage(t: TFunction, error: LoginError): string {
  switch (error.key) {
    case "invalidCredentials":
      return t("pairing:tvLoginInvalid");
    case "accountRefused":
      return t("pairing:tvLoginRefused");
    case "tooManyAttempts":
      return t("pairing:tvLoginTooMany");
    case "tooManyPairings":
      return t("pairing:tvLoginTooManyPairings");
    case "jellyfinUnreachable":
      return t("pairing:tvLoginJellyfinDown");
    case "connectionTimeout":
      return t("auth:connectionTimeout");
    case "cannotReachServer":
      return t("auth:cannotReachServer");
    case "serverError":
      return error.status ? t("pairing:tvLoginServerError", { status: String(error.status) }) : t("pairing:tvLoginFailed");
  }
}

const styles = StyleSheet.create({
  server: { flexDirection: "row", alignItems: "center", gap: 12, marginBottom: 20 },
  serverUrl: { ...fonts.semibold, fontSize: 26, lineHeight: 36, color: colors.textSecondary, flexShrink: 1 },
  quick: { flexDirection: "row", alignItems: "center", gap: 24, borderRadius: 28, paddingHorizontal: 30, paddingVertical: 20, marginBottom: 18 },
  quickText: { flex: 1 },
  quickTitle: { ...fonts.bold, fontSize: 28, lineHeight: 38 },
  quickHint: { ...fonts.medium, fontSize: 23, lineHeight: 31 },
  quickCode: { ...fonts.displayMid, fontSize: 60, lineHeight: 70, letterSpacing: 3 },
  fields: { gap: 14 },
  actions: { flexDirection: "row", gap: 16, marginTop: 30 },
});
