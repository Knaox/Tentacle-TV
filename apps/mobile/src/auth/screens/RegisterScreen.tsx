import { useRef, useState } from "react";
import type { TextInput } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { Field } from "@/kit";
import { askSession } from "@/session/engineSession";
import { usePasswordMin } from "@/me/account/usePasswordMin";
import { failureText } from "../entry/entryWords";
import { Gate } from "../gate/Gate";
import { GateButton } from "../gate/GateButton";
import { GateLink, GateNotice } from "../gate/GateLinks";
import { EngineRefusal } from "../signInFailure";

/** « Rejoindre la bande » : créer son compte avec la clé reçue de l'administrateur, puis se connecter. */
export function RegisterScreen() {
  const { t } = useTranslation("auth");
  const router = useRouter();
  const nameField = useRef<TextInput>(null);
  const secretField = useRef<TextInput>(null);
  const againField = useRef<TextInput>(null);
  const [inviteKey, setInviteKey] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [again, setAgain] = useState("");
  const [againLeft, setAgainLeft] = useState(false);
  const [secret, setSecret] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Le plancher du serveur : dit avant l'envoi, jamais après.
  const shortest = usePasswordMin();
  const ready = !!inviteKey.trim() && !!username.trim() && password.length >= (shortest ?? 1) && password === again;
  // L'écart ne se dit qu'une fois la confirmation quittée, ou aussi longue que le mot de passe : pas de rouge à chaque frappe.
  const differs = again.length > 0 && again !== password && (againLeft || again.length >= password.length);
  const toLogin = () => router.replace("/(auth)/login");
  const eye = { show: t("showPassword"), hide: t("hidePassword") };

  const submit = async () => {
    if (busy || !ready) return;
    setError(null);
    setBusy(true);
    const answer = await askSession({
      domain: "accounts", type: "register", serverUrl: null, inviteKey: inviteKey.trim(), username: username.trim(), password,
    });
    if (answer.ok) return toLogin();
    setError(await failureText(new EngineRefusal(answer.code), "register", t));
    setBusy(false);
  };

  return (
    <Gate long title={t("joinTitle")} lead={`${t("invitationOnly")}.`} shy={secret}>
      <Field
        label={t("inviteKey")} value={inviteKey} onChange={setInviteKey} placeholder={t("inviteKeyPlaceholder")}
        autoCapitalize="none" autoCorrect={false} returnKeyType="next" submitBehavior="submit" editable={!busy}
        onSubmitEditing={() => nameField.current?.focus()}
      />
      <Field
        ref={nameField} label={t("username")} value={username} onChange={setUsername} placeholder={t("usernamePlaceholder")}
        autoCapitalize="none" autoCorrect={false} autoComplete="username-new" textContentType="username" returnKeyType="next"
        submitBehavior="submit" editable={!busy} onSubmitEditing={() => secretField.current?.focus()}
      />
      <Field
        ref={secretField} label={t("password")} value={password} onChange={setPassword} placeholder={shortest === undefined ? "" : t("passwordAtLeast", { count: shortest })}
        secret={eye} autoCapitalize="none" autoComplete="new-password" textContentType="newPassword" returnKeyType="next" submitBehavior="submit"
        editable={!busy} onFocus={() => setSecret(true)} onBlur={() => setSecret(false)} onSubmitEditing={() => againField.current?.focus()}
      />
      <Field
        ref={againField} label={t("confirmPassword")} value={again} onChange={setAgain} placeholder={t("confirmPasswordPlaceholderShort")}
        error={differs ? t("passwordMismatch") : null} secret={eye} autoCapitalize="none" autoComplete="new-password"
        textContentType="newPassword" returnKeyType="go" editable={!busy} onFocus={() => setSecret(true)}
        onBlur={() => { setSecret(false); setAgainLeft(true); }} onSubmitEditing={() => void submit()}
      />
      {error ? <GateNotice>{error}</GateNotice> : null}
      <GateButton busy={busy} disabled={!ready} onPress={() => void submit()}>{t("createMyAccount")}</GateButton>
      <GateLink center before={t("alreadyHaveAccount")} onPress={toLogin}>{t("signIn")}</GateLink>
    </Gate>
  );
}
