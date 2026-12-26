import { useState, useRef } from "react";
import { View, TextInput } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { isSessionExpired } from "../auth/sessionState";
import { AuthScreenFrame } from "../components/auth/AuthScreenFrame";
import { AuthTextField } from "../components/auth/AuthTextField";
import { AuthLink, AuthNotice, AuthPrimaryButton } from "../components/auth/AuthControls";
import { signInErrorText } from "@/problems/signInMessage";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { signInToServer } from "@/session/engineSession";

export function LoginScreen() {
  const { t } = useTranslation("auth");
  const passwordRef = useRef<TextInput>(null);
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Arrivé ici parce que la session a expiré : le dire, plutôt qu'un formulaire muet.
  const [expired] = useState(() => isSessionExpired());
  const { serverUrl } = useServerUrl();
  const router = useRouter();

  // Connecté : la garde (`AuthRedirect`) mène à l'accueil dès que le moteur a ouvert la session.
  const handleLogin = async () => {
    if (!username || !password) return;
    setError(null);
    setLoading(true);
    try {
      await signInToServer(username, password);
    } catch (err) {
      // Jamais « Network request failed » : la cause, en mots de spectateur.
      setError(signInErrorText(err, t));
    } finally {
      setLoading(false);
    }
  };

  // Le serveur visé, lu (jamais écrit) : on sait à QUI on donne son mot de passe.
  const serverHost = hostOf(serverUrl);

  return (
    <AuthScreenFrame
      title={t("signInTitle")}
      subtitle={t("signInSubtitle")}
      showLanguage
      footer={
        <>
          <AuthLink prefix={t("noAccount")} label={t("createAccount")} onPress={() => router.push("/(auth)/register")} />
          <AuthLink prefix={serverHost ?? undefined} label={t("changeServer")} onPress={() => router.replace("/server-setup")} />
        </>
      }
    >
      <AuthTextField
        label={t("username")}
        icon="user"
        value={username}
        onChangeText={setUsername}
        autoCapitalize="none"
        autoCorrect={false}
        autoComplete="username"
        textContentType="username"
        returnKeyType="next"
        submitBehavior="submit"
        onSubmitEditing={() => passwordRef.current?.focus()}
      />
      <View style={{ marginTop: 16 }}>
        <AuthTextField
          ref={passwordRef}
          label={t("password")}
          icon="lock"
          password
          value={password}
          onChangeText={setPassword}
          autoComplete="current-password"
          textContentType="password"
          returnKeyType="go"
          onSubmitEditing={handleLogin}
        />
      </View>
      <View style={{ alignItems: "flex-end", marginTop: 4, marginRight: -8 }}>
        <AuthLink label={t("forgotPassword")} onPress={() => router.push("/(auth)/forgot-password")} />
      </View>

      {error && <AuthNotice tone="error" style={{ marginTop: 8 }}>{error}</AuthNotice>}
      {!error && expired && <AuthNotice tone="info" style={{ marginTop: 8 }}>{t("sessionExpired")}</AuthNotice>}

      <AuthPrimaryButton
        label={t("signIn")}
        loadingLabel={t("signingIn")}
        loading={loading}
        disabled={!username || !password}
        onPress={handleLogin}
        style={{ marginTop: 16 }}
      />
    </AuthScreenFrame>
  );
}

function hostOf(url: string | null): string | null {
  if (!url) return null;
  const match = /^[a-z]+:\/\/([^/?#]+)/i.exec(url);
  return match ? match[1] : url;
}
