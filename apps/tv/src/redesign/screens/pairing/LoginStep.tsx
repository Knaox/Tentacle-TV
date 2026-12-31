import { memo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import {
  PAIRING_ACTIONS_GROUP, PAIRING_PASSWORD_KEY, PAIRING_SIGN_IN_KEY, PAIRING_USERNAME_KEY, PAIRING_USE_CODE_KEY, loginKeyboardSubmits, loginSubmitPress,
} from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { FormStage } from "./FormStage";
import { JellyfinCodeBand } from "./JellyfinCodeBand";
import { PairingField, type PairingFieldHandle } from "./PairingField";
import type { JellyfinCode, LoginError } from "./pairingTypes";
import { serverHost } from "./readable";

/**
 * L'identifiant et le mot de passe, après le serveur saisi à la main : le
 * serveur visé (on sait à QUI on donne son mot de passe), les deux champs, puis
 * « Se connecter » et le recours, « Revenir au QR code » (celui de ce serveur ;
 * absent sans `onUseCode`). L'erreur de la connexion se lit au pied (`FormStage`).
 * `jellyfin` : un Jellyfin en direct — son code Quick Connect au-dessus des
 * champs (`JellyfinCodeBand`), et un mot de passe qui peut rester vide.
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
  jellyfin,
  onSubmit,
  onUseCode,
}: {
  serverUrl: string;
  username: string;
  password: string;
  signingIn: boolean;
  error: LoginError | null;
  jellyfin?: JellyfinCode;
  onChangeUsername?: (username: string) => void;
  onChangePassword?: (password: string) => void;
  onSubmit?: () => void;
  onUseCode?: () => void;
}) {
  const { t } = useTranslation(["auth", "pairing"]);
  const usernameField = useRef<PairingFieldHandle>(null);
  const passwordField = useRef<PairingFieldHandle>(null);
  const passwordOffered = useRef<string | null>(null);
  // « Se connecter » et la validation d'un clavier : la règle de tv-core (`session/loginForm`).
  const submit = () => {
    const press = loginSubmitPress({ username, password }, passwordOffered.current === username);
    if (press === "openUsername") usernameField.current?.open();
    else if (press === "openPassword") {
      // Chez Jellyfin, un compte peut n'avoir aucun mot de passe : laissé vide, l'appui suivant envoie.
      if (jellyfin) passwordOffered.current = username;
      passwordField.current?.open();
    } else {
      passwordOffered.current = null;
      onSubmit?.();
    }
  };
  const submitIfComplete = () => {
    if (loginKeyboardSubmits({ username, password })) onSubmit?.();
  };

  return (
    <FormStage title={t("pairing:tvSignInTitle")} note={`${t("pairing:tvSignInNote", { server: serverHost(serverUrl) })}${jellyfin ? ` ${t("pairing:directPasswordOptional")}` : ""}`} error={error ? loginMessage(t, error) : null}>
      {jellyfin ? <JellyfinCodeBand code={jellyfin} /> : null}
      <View style={styles.fields}>
        <PairingField
          ref={usernameField}
          focusKey={PAIRING_USERNAME_KEY}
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
          focusKey={PAIRING_PASSWORD_KEY}
          icon="lock"
          label={t("auth:password")}
          value={password}
          placeholder={t("pairing:tvPasswordPlaceholder")}
          keyboard={{ textContentType: "password", autoComplete: "password", returnKeyType: "done" }}
          onChangeText={onChangePassword}
          onSubmitEditing={submitIfComplete}
        />
      </View>
      <FocusGroup focusKey={PAIRING_ACTIONS_GROUP} style={styles.actions}>
        <PillButton
          variant="brand"
          label={signingIn ? t("auth:signingIn") : t("auth:signIn")}
          focusKey={PAIRING_SIGN_IN_KEY}
          onPress={signingIn ? undefined : submit}
        />
        {jellyfin === undefined ? (
          <PillButton label={t("pairing:tvBackToQr")} focusKey={PAIRING_USE_CODE_KEY} onPress={signingIn ? undefined : onUseCode} />
        ) : null}
      </FocusGroup>
    </FormStage>
  );
});

/** Chaque refus a sa phrase, qui dit quoi faire. */
function loginMessage(t: TFunction, error: LoginError): string {
  if ("message" in error) return error.message;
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
  fields: { gap: 14 },
  actions: { flexDirection: "row", gap: 16, marginTop: 26 },
});
