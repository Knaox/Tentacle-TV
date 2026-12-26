import { useState } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { Field } from "@/kit";
import { askSession } from "@/session/engineSession";
import { Gate } from "../gate/Gate";
import { GateButton } from "../gate/GateButton";
import { GateLink } from "../gate/GateLinks";

/**
 * « Mot de passe oublié » : seul l'administrateur du serveur peut le changer. La demande lui part d'ici, sous le nom
 * du compte ; le serveur répond de même que le compte existe ou non.
 */
export function ForgotPasswordScreen() {
  const { t } = useTranslation("auth");
  const router = useRouter();
  const [username, setUsername] = useState("");
  const [busy, setBusy] = useState(false);
  const [sent, setSent] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const toLogin = () => router.replace("/(auth)/login");

  const submit = async () => {
    if (busy || !username.trim()) return;
    setError(null);
    setBusy(true);
    const answer = await askSession({ domain: "accounts", type: "passwordResetRequest", serverUrl: null, username: username.trim() });
    setBusy(false);
    if (answer.ok) setSent(true);
    else setError(t(answer.code === "rate_limited" ? "registerRefusal.rate_limited" : "requestFailed"));
  };

  if (sent) {
    return (
      <Gate title={t("forgotPasswordSentTitle")} lead={t("forgotPasswordSuccess")}>
        <GateButton onPress={toLogin}>{t("backToSignIn")}</GateButton>
      </Gate>
    );
  }
  return (
    <Gate title={t("forgotPasswordTitle")} lead={t("forgotPasswordAdmin")}>
      <Field
        label={t("username")} value={username} onChange={(text) => { setUsername(text); setError(null); }} placeholder={t("usernamePlaceholder")}
        error={error} autoCapitalize="none" autoCorrect={false} autoComplete="username" textContentType="username" returnKeyType="send"
        editable={!busy} onSubmitEditing={() => void submit()}
      />
      <GateButton busy={busy} disabled={!username.trim()} onPress={() => void submit()}>{t("sendRequest")}</GateButton>
      <GateLink center onPress={toLogin}>{t("backToSignIn")}</GateLink>
    </Gate>
  );
}
